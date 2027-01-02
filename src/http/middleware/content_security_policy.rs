use laravel::axum::body::{Body, to_bytes};
use laravel::axum::http::{HeaderName, HeaderValue, StatusCode, header};
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::config::site::Site;
use crate::support::csp;

const MAX_PAGE_BYTES: usize = 8 * 1024 * 1024;

/// Adds a content security policy to the pages, computed from the final body so that it also covers cached pages. It only
/// reports what it would have blocked, until `CSP_ENFORCE` is on.
#[middleware]
pub async fn add_content_security_policy(request: Request, next: Next) -> Response {
    let response = next.run(request).await;
    let config = laravel::config();
    let site = config.section::<Site>();

    if site.csp_report_uri.is_empty() || !is_html_document(&response) {
        return response;
    }

    let (mut parts, body) = response.into_http().into_parts();
    let Ok(bytes) = to_bytes(body, MAX_PAGE_BYTES).await else {
        return Response::new(StatusCode::INTERNAL_SERVER_ERROR);
    };
    let policy = csp::build(
        &csp::inline_script_hashes(&String::from_utf8_lossy(&bytes)),
        &site.csp_report_uri,
        &site.csp_img_src_extra,
        // The switch to the other site posts its ticket there
        site.site_switch_secret.as_ref().map_or("", |_| &site.site_switch_url),
    );
    let header_name = if site.csp_enforce {
        "content-security-policy"
    } else {
        "content-security-policy-report-only"
    };

    for (name, value) in [
        (header_name, policy),
        ("reporting-endpoints", csp::reporting_endpoints(&site.csp_report_uri)),
    ] {
        if let Ok(value) = HeaderValue::from_str(&value) {
            parts.headers.insert(HeaderName::from_static(name), value);
        }
    }

    Response::from_http(laravel::axum::http::Response::from_parts(parts, Body::from(bytes)))
}

fn is_html_document(response: &Response) -> bool {
    let status = response.status();
    if status == StatusCode::NOT_MODIFIED || status.is_redirection() || response.headers().contains_key("x-inertia") {
        return false;
    }

    response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.to_lowercase().contains("text/html"))
}
