use laravel::prelude::*;

use crate::http::handlers::{discord_user_settings, internal_api};
use crate::http::middleware::internal_service;

/// Used by the API server only. They are not in the `api` group on purpose: that one limits requests per IP address, and the
/// API server makes several calls for each request it gets.
pub fn routes(route: &mut Router) {
    route.middleware(internal_service).prefix("/internal").group(|route| {
        route.post("/keys/validate", internal_api::validate_key);
        route.get("/settings/{discord_user_id}", discord_user_settings::show);
        route.patch("/settings/{discord_user_id}", internal_api::update_settings);
        route.post("/command-telemetry", internal_api::command_telemetry);
    });
}
