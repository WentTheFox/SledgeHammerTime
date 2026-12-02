use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::support::lang;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let locale = lang::resolve_locale(request.header("accept-language"));

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            locale,
            translations => lang::namespaces(locale, &["global"]),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
