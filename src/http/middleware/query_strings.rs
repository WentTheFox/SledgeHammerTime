use laravel::axum::http::{HeaderValue, header::HeaderName};
use laravel::http::{Method, Next, middleware};
use laravel::prelude::*;

use crate::support::locales;

/// The pages with a cache of their own, which only the language pages with a query that changes them are worth keeping
const CLEANED_PAGES: [&str; 4] = ["", "/app", "/legal", "/analytics"];
/// What the picker reads from its page's URL
const PICKER_PARAMETERS: [&str; 2] = ["t", "tz"];

/// Sends the public pages to their plain URL when the query holds nothing they use (tracking parameters and the like),
/// and tells search engines not to index the variants of a page that remain.
#[middleware]
pub async fn clean_query_strings(request: Request, next: Next) -> Response {
    let pairs = query_pairs(&request);

    if request.method() == Method::GET
        && let Some(page) = public_page(&request)
    {
        let kept: Vec<&str> = pairs
            .iter()
            .filter(|(name, _)| page.is_empty() && PICKER_PARAMETERS.contains(name))
            .map(|(_, pair)| *pair)
            .collect();

        if kept.len() != pairs.len() {
            let query = if kept.is_empty() {
                String::new()
            } else {
                format!("?{}", kept.join("&"))
            };

            return Redirect::to(format!("{}{query}", request.path())).into_response();
        }
    }

    let is_variant = pairs.iter().any(|(name, _)| *name == "amp")
        || (locales::is_language_home(request.path())
            && pairs.iter().any(|(name, _)| PICKER_PARAMETERS.contains(name)));

    let mut response = next.run(request).await;

    if is_variant {
        response.headers_mut().insert(
            HeaderName::from_static("x-robots-tag"),
            HeaderValue::from_static("noindex"),
        );
    }

    response
}

/// The path of a public page after its language, empty for the language's home page
fn public_page(request: &Request) -> Option<&'static str> {
    let path = request.path().trim_end_matches('/');
    let rest = path
        .trim_start_matches('/')
        .strip_prefix(locales::first_segment(path))?;

    locales::is_route(locales::first_segment(path))
        .then(|| CLEANED_PAGES.iter().find(|page| **page == rest).copied())
        .flatten()
}

/// The name of each query parameter with the raw text of the pair
fn query_pairs(request: &Request) -> Vec<(&str, &str)> {
    request
        .uri()
        .query()
        .unwrap_or_default()
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| (pair.split('=').next().unwrap_or_default(), pair))
        .collect()
}
