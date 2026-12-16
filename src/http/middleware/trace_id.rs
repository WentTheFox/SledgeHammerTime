use laravel::axum::http::{HeaderName, HeaderValue};
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use opentelemetry::trace::TraceContextExt;
use tracing_opentelemetry::OpenTelemetrySpanExt;

use tracing::Instrument;

use crate::support::trace_opt_out;

/// Has to be the first global middleware: it replaces the span everything after it runs in.
#[middleware]
pub async fn respect_trace_opt_out(request: Request, next: Next) -> Response {
    if !trace_opt_out::opted_out(&request) {
        return next.run(request).await;
    }

    let span = trace_opt_out::unrecorded_span();

    trace_opt_out::scope(next.run(request)).instrument(span).await
}

/// Tells the page which trace its request is in, so that a failed request can be reported with it. Visitors who opted out of
/// performance monitoring get no header, which also keeps the page from showing them an id.
#[middleware]
pub async fn add_trace_id_header(request: Request, next: Next) -> Response {
    // Taken before the request is handled: by the time the response is returned the instrumentation of the code that handled
    // it can have left the context without the span
    let trace_id = current_trace_id().filter(|_| !trace_opt_out::opted_out(&request));
    let mut response = next.run(request).await;

    if let Some(value) = trace_id.and_then(|id| HeaderValue::from_str(&id).ok()) {
        response
            .headers_mut()
            .insert(HeaderName::from_static("x-trace-id"), value);
    }

    response
}

pub fn current_trace_id() -> Option<String> {
    let context = tracing::Span::current().context();
    let span = context.span();
    let span_context = span.span_context();

    span_context.is_valid().then(|| span_context.trace_id().to_string())
}
