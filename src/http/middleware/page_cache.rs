use laravel::axum::body::{Body, to_bytes};
use laravel::axum::http::{HeaderValue, StatusCode, header};
use laravel::cache;
use laravel::http::{Method, Next, middleware};
use laravel::prelude::*;
use laravel::time::{Timestamp, fmt::strtime};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::config::page_cache::PageCache;
use crate::config::site::Site;
use crate::http::middleware::remember_language;
use crate::support::{local_settings, locales};

const HTTP_DATE: &str = "%a, %d %b %Y %H:%M:%S GMT";
const MAX_PAGE_BYTES: usize = 8 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
struct CachedPage {
    html: String,
    last_modified: i64,
}

/// Serves a language's page from the cache and stores it after the first full server-side render.
///
/// It has to wrap the Inertia middleware: the page only becomes HTML, and goes through the SSR server, at the end of that
/// chain, so a route middleware would only ever see the unrendered page. That also means it sees every web request, and
/// only answers for the home page of a language (`/en`).
///
/// The cache holds one page per language and theme: the page does not depend on the visitor, except for the theme they chose.
#[middleware]
pub async fn cache_page(request: Request, next: Next) -> Response {
    let config = laravel::config();
    let settings = config.section::<PageCache>();

    // Inertia visits get fresh props, and a request for another host (a raw server address) is not the public site.
    // A cached page's data holds the plain URL, which would make the browser drop the query a visit came with.
    let segment = locales::first_segment(request.path());
    let is_language_page = locales::is_language_home(request.path());

    if !settings.enabled
        || !is_language_page
        || request.method() != Method::GET
        || request.header("x-inertia").is_some()
        || request.full_url().contains('?')
        || !is_app_host(&request, &config.app.url)
    {
        return next.run(request).await;
    }

    // Cached HTML names the hashed assets of the build that rendered it, so every build keeps its own pages
    let key = format!(
        "page-html-{}-{}-{}-v{}",
        config.section::<Site>().build,
        locales::for_request(&request),
        local_settings::theme(&request).unwrap_or("system"),
        settings.version
    );
    let if_modified_since = request.header("if-modified-since").and_then(parse_http_date);

    // A broken cache must never break the page
    match cache::get::<CachedPage>(&key).await {
        Ok(Some(cached)) if is_complete_page(&cached.html) => {
            // The route middleware that remembers the visitor's language does not run for a cached page
            remember_language(&request, segment);

            return serve(cached, if_modified_since);
        }
        Ok(Some(_)) => {
            let _ = cache::forget(&key).await;
        }
        Ok(None) => {}
        Err(error) => tracing::warn!(%error, "reading the page cache failed"),
    }

    let response = next.run(request).await;

    if response.status() != StatusCode::OK {
        return response;
    }

    let (parts, body) = response.into_http().into_parts();
    let Ok(bytes) = to_bytes(body, MAX_PAGE_BYTES).await else {
        return Response::new(StatusCode::INTERNAL_SERVER_ERROR);
    };
    let mut response = Response::from_http(laravel::axum::http::Response::from_parts(
        parts,
        Body::from(bytes.clone()),
    ));

    let Ok(html) = String::from_utf8(bytes.to_vec()) else {
        return response;
    };
    if !is_complete_page(&html) || !is_shared_page(&html) || !is_rendered_by(&html, &config.section::<Site>().build) {
        return response;
    }

    let last_modified = laravel::now().timestamp().as_second();
    set_cache_headers(&mut response, last_modified);

    if let Err(error) = cache::put(&key, CachedPage { html, last_modified }, 1.day()).await {
        tracing::warn!(%error, "writing the page cache failed");
    }

    response
}

/// True only for a whole document that the SSR server rendered. When it is unreachable the page falls back to an empty
/// mount element, which must never be stored, and neither may a document that was cut short.
pub fn is_complete_page(html: &str) -> bool {
    html.contains("<!DOCTYPE html")
        && html.contains("</html>")
        && html.contains(r#"data-server-rendered="true""#)
        && page_data(html).is_some_and(|page| page.get("component").is_some())
}

/// Whether the SSR server that rendered the page is of the app's own build. During a rollout a new app can still reach the
/// old SSR process, whose page would not hydrate with the new assets and must not be kept for a day under the new build.
/// The frontend shortens the commit hash differently from place to place, so the two are compared by their first letters.
pub fn is_rendered_by(html: &str, build: &str) -> bool {
    // A local build has no commit to compare
    if build == "dev" {
        return true;
    }

    let wanted = &build[..build.len().min(7)];

    html.split(r#"data-ssr-build=""#)
        .nth(1)
        .is_some_and(|rest| rest.starts_with(wanted))
}

/// A page that shows a flash message, validation errors or the logged-in user belongs to one visitor
pub fn is_shared_page(html: &str) -> bool {
    let Some(page) = page_data(html) else {
        return false;
    };
    let props = &page["props"];

    props["status"].is_null()
        && props["auth"]["user"].is_null()
        && props["errors"].as_object().is_none_or(|errors| errors.is_empty())
        // Flash data is not a prop, and can hold secrets such as a newly created API key
        && page["flash"].as_object().is_none_or(|flash| flash.is_empty())
}

fn page_data(html: &str) -> Option<Value> {
    // Not just the first JSON script: the head has one of its own, the Discord embed
    let marker = html.find(r#"<script data-page="app""#)?;
    let start = marker + html[marker..].find('>')? + 1;
    let end = start + html[start..].find("</script>")?;

    serde_json::from_str(&html[start..end]).ok()
}

fn serve(cached: CachedPage, if_modified_since: Option<i64>) -> Response {
    let not_modified = if_modified_since.is_some_and(|since| since >= cached.last_modified);

    let mut response = if not_modified {
        Response::new(StatusCode::NOT_MODIFIED)
    } else {
        let mut response = Response::new(cached.html);
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("text/html; charset=UTF-8"),
        );
        response
    };
    set_cache_headers(&mut response, cached.last_modified);

    response
}

fn set_cache_headers(response: &mut Response, last_modified: i64) {
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=0, must-revalidate"),
    );
    if let Some(date) = Timestamp::from_second(last_modified)
        .ok()
        .and_then(|timestamp| HeaderValue::from_str(&timestamp.strftime(HTTP_DATE).to_string()).ok())
    {
        response.headers_mut().insert(header::LAST_MODIFIED, date);
    }
}

fn parse_http_date(value: &str) -> Option<i64> {
    let date_time = strtime::parse(HTTP_DATE, value).ok()?.to_datetime().ok()?;
    let zoned = date_time.in_tz("UTC").ok()?;

    Some(zoned.timestamp().as_second())
}

fn is_app_host(request: &Request, app_url: &str) -> bool {
    let without_port = |authority: &str| authority.split(':').next().unwrap_or_default().to_ascii_lowercase();
    let authority = app_url.split_once("://").map_or(app_url, |(_, rest)| rest);
    let authority = authority.split('/').next().unwrap_or_default();

    authority.is_empty() || without_port(authority) == without_port(&request.host())
}
