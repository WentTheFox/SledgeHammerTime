use laravel::prelude::*;

use crate::http::handlers::{localization, picker, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", picker::show);
    route.get("/welcome", welcome::show);
    route.get("/localization", localization::show);

    route.fallback(async || laravel::abort(404));
}
