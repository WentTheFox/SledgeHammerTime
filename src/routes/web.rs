use laravel::prelude::*;

use crate::http::handlers::{discord, localization, picker, status, welcome};
use crate::http::middleware::redirect_to_detected_language;
use crate::support::locales;

pub fn routes(route: &mut Router) {
    route.middleware(redirect_to_detected_language).group(|route| {
        route.get("/", picker::show);

        for path in locales::paths() {
            route.get(&path, picker::show);
        }
    });
    route.get("/status", status::show);
    route.get("/discord", discord::show);
    route.get("/welcome", welcome::show);
    route.get("/localization", localization::show);

    route.fallback(async || laravel::abort(404));
}
