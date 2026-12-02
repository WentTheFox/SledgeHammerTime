use laravel::http::{Method, Next, middleware};
use laravel::prelude::*;
use laravel_rust_i18n::laravel::translator;

use crate::support::locales;

const SESSION_LOCALE_KEY: &str = "app_locale";

/// Sends a page without a language in its URL to the visitor's language: the one they picked last, otherwise the best
/// match for their browser. A page with an outdated spelling of a language goes to the current one.
#[middleware]
pub async fn redirect_to_detected_language(request: Request, next: Next) -> Response {
    if request.method() != Method::GET {
        return next.run(request).await;
    }

    let segment = locales::first_segment(request.path());

    if locales::is_route(segment) {
        remember_language(&request, segment);

        return next.run(request).await;
    }

    let route = locales::current_route(segment).unwrap_or_else(|| detect_route(&request));

    redirect_to_language(&request, route, segment)
}

/// Guards the pages that have a language in their URL (`/{language}/legal`): an outdated spelling of a language goes to the
/// current one, and anything that is not a language is a 404, so the `{language}` placeholder does not swallow other paths.
#[middleware]
pub async fn require_language_in_url(request: Request, next: Next) -> Response {
    let segment = locales::first_segment(request.path());

    if locales::is_route(segment) {
        if request.method() == Method::GET {
            remember_language(&request, segment);
        }

        return next.run(request).await;
    }

    match locales::current_route(segment) {
        Some(route) => redirect_to_language(&request, route, segment),
        None => laravel::abort(404).into_response(),
    }
}

fn redirect_to_language(request: &Request, route: &str, segment: &str) -> Response {
    let rest = request
        .path()
        .trim_start_matches('/')
        .strip_prefix(segment)
        .unwrap_or(request.path());
    let query = request
        .full_url()
        .split_once('?')
        .map(|(_, query)| format!("?{query}"))
        .unwrap_or_default();

    Redirect::to(format!("/{route}{rest}{query}")).into_response()
}

fn detect_route(request: &Request) -> &'static str {
    let remembered = request
        .session()
        .ok()
        .and_then(|session| session.get::<String>(SESSION_LOCALE_KEY))
        .and_then(|locale| locales::route_for_locale(&locale));

    remembered
        .or_else(|| locales::route_for_locale(translator().resolve_locale(request.header("accept-language"))))
        .unwrap_or(locales::FALLBACK_ROUTE)
}

pub fn remember_language(request: &Request, route: &str) {
    let Some((_, locale)) = locales::routes().find(|(candidate, _)| *candidate == route) else {
        return;
    };

    if let Ok(session) = request.session() {
        session.put(SESSION_LOCALE_KEY, locale);
    }
}
