use laravel::prelude::*;

use crate::http::handlers::{localization, picker, welcome};
use crate::http::middleware::redirect_to_detected_language;

pub fn routes(route: &mut Router) {
    route.middleware(redirect_to_detected_language).group(|route| {
        route.get("/", picker::show);
        route.get("/{locale}", picker::show);
    });
    route.get("/welcome", welcome::show);
    route.get("/localization", localization::show);

    route.fallback(async || laravel::abort(404));
}
