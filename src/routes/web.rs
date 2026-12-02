use laravel::prelude::*;

use crate::http::handlers::{localization, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/localization", localization::show);

    route.fallback(async || laravel::abort(404));
}
