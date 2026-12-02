use laravel::prelude::*;

use crate::http::handlers::api;

pub fn routes(route: &mut Router) {
    route.get("/version", api::version);
    route.get("/ntp", api::ntp);
}
