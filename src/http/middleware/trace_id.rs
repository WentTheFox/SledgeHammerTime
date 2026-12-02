use laravel::axum::http::{HeaderName, HeaderValue};
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use opentelemetry::trace::TraceContextExt;
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::config::site::Site;

/// Tells the page which trace its request is in, so that a failed request can be reported with it. Visitors who opted out of
/// performance monitoring get no header, which also keeps the page from showing them an id.
#[middleware]
pub async fn add_trace_id_header(request: Request, next: Next) -> Response {
    // Taken before the request is handled: by the time the response is returned the instrumentation of the code that handled
    // it can have left the context without the span
    let trace_id = current_trace_id().filter(|_| !opted_out(&request));
    let mut response = next.run(request).await;

    if let Some(value) = trace_id.and_then(|id| HeaderValue::from_str(&id).ok()) {
        response
            .headers_mut()
            .insert(HeaderName::from_static("x-trace-id"), value);
    }

    response
}

fn current_trace_id() -> Option<String> {
    let context = tracing::Span::current().context();
    let span = context.span();
    let span_context = span.span_context();

    span_context.is_valid().then(|| span_context.trace_id().to_string())
}

/// The cookie holds the time the choice expires, and is empty once it is withdrawn
fn opted_out(request: &Request) -> bool {
    let name = laravel::config().section::<Site>().trace_opt_out_cookie.clone();

    request
        .cookie(&name)
        .is_some_and(|value| !value.is_empty() && value.chars().all(|c| c.is_ascii_digit()))
}
