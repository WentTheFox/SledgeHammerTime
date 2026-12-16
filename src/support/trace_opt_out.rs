//! Keeps visitors who opted out of performance monitoring out of the traces, as the privacy policy promises.
//!
//! The framework opens and samples a request's span before any middleware of the app runs, so it takes three parts: that span
//! is marked and dropped on its way to the exporter, everything else the request does runs under a parent that is not sampled
//! (which also reaches the jobs it queues), and its pages are not sent to the SSR server, which records traces of its own.

use std::collections::HashMap;
use std::future::Future;
use std::time::Duration;

use inertia::ssr::{Gateway, Rendered};
use laravel::config::Config;
use laravel::config::opentelemetry::{OpenTelemetry, Sampler as Configured};
use laravel::prelude::*;
use opentelemetry::trace::{Link, SpanContext, SpanKind, TraceContextExt, TraceFlags};
use opentelemetry::{Context, KeyValue, TraceId, Value};
use opentelemetry_otlp::{WithExportConfig, WithHttpConfig};
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::error::OTelSdkResult;
use opentelemetry_sdk::resource::TelemetryResourceDetector;
use opentelemetry_sdk::trace::{
    BatchSpanProcessor, Sampler, SamplingDecision, SamplingResult, SdkTracerProvider, ShouldSample, Span as SdkSpan,
    SpanData, SpanProcessor,
};
use tracing::Span;
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::config::site::Site;

const DROPPED: &str = "app.trace_opt_out";

tokio::task_local! {
    static OPTED_OUT: ();
}

/// The cookie holds the time the choice expires, and is empty once it is withdrawn
pub fn opted_out(request: &Request) -> bool {
    let name = laravel::config().section::<Site>().trace_opt_out_cookie.clone();

    request
        .cookie(&name)
        .is_some_and(|value| !value.is_empty() && value.chars().all(|c| c.is_ascii_digit()))
}

/// The span that the rest of an opted-out request runs in. Has to be called in the request's own span.
pub fn unrecorded_span() -> Span {
    let request_span = Span::current();
    let context = request_span.context();
    let recorded = context.span().span_context().clone();
    if !recorded.is_valid() {
        return request_span;
    }

    request_span.set_attribute(DROPPED, true);
    let parent = SpanContext::new(
        recorded.trace_id(),
        recorded.span_id(),
        TraceFlags::default(),
        true,
        recorded.trace_state().clone(),
    );
    let span = tracing::info_span!(parent: None, "opted_out");
    let _ = span.set_parent(Context::new().with_remote_span_context(parent));

    span
}

pub async fn scope<F: Future>(request: F) -> F::Output {
    OPTED_OUT.scope((), request).await
}

/// Keeps the pages of an opted-out request, error pages included, away from the SSR server
pub fn without_ssr(config: inertia::Config) -> inertia::Config {
    if OPTED_OUT.try_with(|()| ()).is_ok() {
        config.ssr(ClientSide)
    } else {
        config
    }
}

struct ClientSide;

impl Gateway for ClientSide {
    async fn dispatch(&self, _page: &inertia::Page, _request: &inertia::Request) -> Option<Rendered> {
        None
    }
}

/// The exporter the `OTEL_*` variables configure, set up as the framework would, minus the spans of opted-out requests.
/// `None` when traces are not exported.
pub fn tracer_provider(config: &Config) -> Option<SdkTracerProvider> {
    let otel = config.section::<OpenTelemetry>();
    let headers: HashMap<String, String> = otel
        .headers
        .iter()
        .map(|(name, value)| (name.clone(), value.replace('%', "%25")))
        .collect();
    let exporter = opentelemetry_otlp::SpanExporter::builder()
        .with_http()
        .with_endpoint(otel.endpoint.as_ref()?)
        .with_headers(headers)
        .build()
        .expect("the OTEL_* variables configure a valid trace exporter");

    let service_name = otel
        .service_name
        .as_ref()
        .or_else(|| {
            otel.resource_attributes
                .get("service.name")
                .filter(|name| !name.is_empty())
        })
        .unwrap_or(&config.app.name)
        .clone();
    let resource = Resource::builder_empty()
        .with_detector(Box::new(TelemetryResourceDetector))
        .with_attributes(
            otel.resource_attributes
                .iter()
                .map(|(key, value)| KeyValue::new(key.clone(), value.clone())),
        )
        .with_service_name(service_name)
        .build();
    let sampler = match otel.sampler {
        Configured::AlwaysOn => Sampler::AlwaysOn,
        Configured::AlwaysOff => Sampler::AlwaysOff,
        Configured::TraceIdRatio(ratio) => Sampler::TraceIdRatioBased(ratio),
        Configured::ParentBasedAlwaysOn => Sampler::ParentBased(Box::new(Sampler::AlwaysOn)),
        Configured::ParentBasedAlwaysOff => Sampler::ParentBased(Box::new(Sampler::AlwaysOff)),
        Configured::ParentBasedTraceIdRatio(ratio) => Sampler::ParentBased(Box::new(Sampler::TraceIdRatioBased(ratio))),
    };

    Some(
        provider(BatchSpanProcessor::builder(exporter).build(), sampler)
            .with_resource(resource)
            .build(),
    )
}

pub fn provider(
    processor: impl SpanProcessor + 'static,
    sampler: Sampler,
) -> opentelemetry_sdk::trace::TracerProviderBuilder {
    SdkTracerProvider::builder()
        .with_span_processor(WithoutOptedOut(processor))
        .with_sampler(UnderSampledParents(sampler))
}

#[derive(Debug)]
struct WithoutOptedOut<P>(P);

impl<P: SpanProcessor> SpanProcessor for WithoutOptedOut<P> {
    fn on_start(&self, span: &mut SdkSpan, context: &Context) {
        self.0.on_start(span, context);
    }

    fn on_end(&self, span: SpanData) {
        let dropped = span
            .attributes
            .iter()
            .any(|attribute| attribute.key.as_str() == DROPPED && attribute.value == Value::Bool(true));
        if !dropped {
            self.0.on_end(span);
        }
    }

    fn force_flush(&self) -> OTelSdkResult {
        self.0.force_flush()
    }

    fn shutdown_with_timeout(&self, timeout: Duration) -> OTelSdkResult {
        self.0.shutdown_with_timeout(timeout)
    }

    fn set_resource(&mut self, resource: &Resource) {
        self.0.set_resource(resource);
    }
}

/// Never records below a parent that is not sampled, whichever sampler is configured
#[derive(Clone, Debug)]
struct UnderSampledParents(Sampler);

impl ShouldSample for UnderSampledParents {
    fn should_sample(
        &self,
        parent: Option<&Context>,
        trace_id: TraceId,
        name: &str,
        kind: &SpanKind,
        attributes: &[KeyValue],
        links: &[Link],
    ) -> SamplingResult {
        if let Some(context) = parent.filter(|context| context.has_active_span()) {
            let parent = context.span().span_context().clone();
            if parent.is_valid() && !parent.is_sampled() {
                return SamplingResult {
                    decision: SamplingDecision::Drop,
                    attributes: Vec::new(),
                    trace_state: parent.trace_state().clone(),
                };
            }
        }

        self.0.should_sample(parent, trace_id, name, kind, attributes, links)
    }
}
