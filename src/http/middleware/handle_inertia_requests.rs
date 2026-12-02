use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use laravel_rust_i18n::Translator;
use laravel_rust_i18n::laravel::translator;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let i18n = translator();
        let locale = i18n.resolve_locale(request.header("accept-language"));

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            locale,
            languageTag => Translator::language_tag(locale),
            translations => i18n.namespaces(locale, &["global"]),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
