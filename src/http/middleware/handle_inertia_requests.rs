use std::collections::BTreeMap;

use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use laravel_rust_i18n::Translator;
use laravel_rust_i18n::laravel::translator;

use crate::config::site::Site;
use crate::http::middleware::current_trace_id;
use crate::models::User;
use crate::support::{crowdin, github, local_settings, locales, page_cache, read_only, trace_opt_out};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let i18n = translator();
        let locale = locales::for_request(request);
        let config = laravel::config();
        let site = config.section::<Site>();
        let app_url = config.app.url.trim_end_matches('/');
        let home_route = locales::route_for_locale(locale).unwrap_or(locales::FALLBACK_ROUTE);
        let language_routes: BTreeMap<String, &str> = locales::routes()
            .map(|(route, locale)| (Translator::language_tag(locale), route))
            .collect();

        // The cached public pages are the same for everyone, so they leave the user and language credits to `/frontend/*`
        let static_cached = page_cache::is_static_cached_path(request.path());
        let crowdin_data = if static_cached {
            None
        } else {
            // The credits and progress are extras: a failing lookup must not take the page down with it
            crowdin::locale_data(home_route)
                .await
                .inspect_err(|error| tracing::warn!(%error, "could not load the Crowdin credits"))
                .ok()
        };
        let user: Option<User> = if static_cached { None } else { request.user().await? };

        Ok(props! {
            auth => json!({ "user": user.map(|user| user.for_display()) }),
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            locale,
            languageTag => Translator::language_tag(locale),
            homeUrl => format!("/{home_route}"),
            appUrl => app_url,
            canonicalUrl => format!("{app_url}/{home_route}"),
            alternateLanguages => alternate_languages(app_url),
            languageRoutes => language_routes,
            developerUrl => site.developer_url.clone(),
            discordInviteUrl => site.discord_invite_url.clone(),
            // Not on the pages that are cached and served to everyone
            traceId => (!static_cached && !trace_opt_out::opted_out(request))
                .then(current_trace_id)
                .flatten(),
            developerAvatarUrl => site.developer_avatar_url.clone(),
            app => json!({ "crowdinProjectId": site.crowdin_project_identifier, "statusPageUrl": site.status_page_url, "readOnly": read_only::is_active(), "theme": local_settings::theme(request) }),
            crowdinData => crowdin_data,
            contributors => github::contributors().await,
            developerCredit => github::developer().await,
            translations => i18n.namespaces(locale, &["global", "actions", "botInfo"]),
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        trace_opt_out::without_ssr(config)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

fn alternate_languages(app_url: &str) -> Vec<serde_json::Value> {
    let default = std::iter::once(("x-default", locales::FALLBACK_ROUTE));

    locales::routes()
        .map(|(route, _)| (route, route))
        .chain(default)
        .map(|(hreflang, route)| json!({ "hreflang": hreflang, "href": format!("{app_url}/{route}") }))
        .collect()
}
