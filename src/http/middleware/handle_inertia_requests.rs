use std::collections::BTreeMap;

use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use laravel_rust_i18n::Translator;
use laravel_rust_i18n::laravel::translator;

use crate::config::site::Site;
use crate::support::locales;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let i18n = translator();
        let locale = locales::for_request(request);
        let config = laravel::config();
        let site = config.section::<Site>();
        let language_routes: BTreeMap<String, &str> = locales::routes()
            .map(|(route, locale)| (Translator::language_tag(locale), route))
            .collect();

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            locale,
            languageTag => Translator::language_tag(locale),
            languageRoutes => language_routes,
            developerUrl => site.developer_url.clone(),
            developerAvatarUrl => site.developer_avatar_url.clone(),
            app => json!({ "crowdinProjectId": site.crowdin_project_identifier, "statusPageUrl": site.status_page_url, "readOnly": false }),
            translations => i18n.namespaces(locale, &["global"]),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
