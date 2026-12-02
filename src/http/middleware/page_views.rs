use laravel::http::{Method, Next, middleware};
use laravel::prelude::*;

use crate::config::analytics::Analytics;
use crate::jobs::record_page_view::RecordPageView;
use crate::support::browsers::Client;
use crate::support::locales;

/// The pages that are counted. The names are the ones the visits were stored under before, so the history stays whole.
const PAGES: [(&str, &str); 8] = [
    ("", "home"),
    ("/settings", "settings"),
    ("/profile", "profile.edit"),
    ("/legal", "legal"),
    ("/app", "botInfo"),
    ("/api", "api"),
    ("/add-bot", "addBot"),
    ("/analytics", "analytics"),
];

/// Counts the visits of the pages people open, after the page was answered
#[middleware]
pub async fn track_page_views(request: Request, next: Next) -> Response {
    let tracked = visit(&request);
    let response = next.run(request).await;

    if let Some((route_name, locale, client)) = tracked
        && response.status().as_u16() < 400
    {
        // Counting a visit never gets in the way of showing the page
        let job = RecordPageView {
            route_name: route_name.to_owned(),
            locale,
            client,
        };
        if let Err(error) = job.dispatch().await {
            tracing::warn!(%error, "counting a page view failed");
        }
    }

    response
}

fn visit(request: &Request) -> Option<(&'static str, Option<String>, Client)> {
    if request.method() != Method::GET
        || request.header("x-inertia").is_some()
        || !laravel::config().section::<Analytics>().enabled
    {
        return None;
    }

    let path = request.path().trim_end_matches('/');
    let language = locales::first_segment(path);
    let (route_name, locale) = if locales::is_route(language) {
        let rest = path.trim_start_matches('/').strip_prefix(language).unwrap_or_default();
        let (_, route_name) = PAGES.iter().find(|(suffix, _)| *suffix == rest)?;

        (*route_name, Some(locales::for_request(request).to_owned()))
    } else {
        match path {
            "/add-bot" => ("addBotNoLocale", None),
            "/status" => ("status", None),
            _ => return None,
        }
    };

    // The monitors that call the status page are not visitors, so they are not looked at
    let client = if route_name == "status" {
        Client::default()
    } else {
        Client {
            user_agent: request.header("user-agent").map(str::to_owned),
            sec_fetch_mode: request.header("sec-fetch-mode").map(str::to_owned),
            accept_language: request.header("accept-language").map(str::to_owned),
        }
    };

    Some((route_name, locale, client))
}
