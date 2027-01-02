use laravel::cache;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde_json::json;

use crate::config::site::Site;
use crate::models::FaqEntry;

/// A page for uptime monitors that look at the HTML, and for the post-deploy smoke test (`Accept: application/json`) which
/// commit is running and whether its dependencies answer
pub async fn show(request: Request) -> Response {
    if !request.wants_json() {
        return inertia::render("Status/IndexComponent", props! {}).into_response();
    }

    let database = FaqEntry::query().limit(1).get().await.is_ok();
    let cache = cache::get::<String>("health-check").await.is_ok();
    let healthy = database && cache;
    let build: String = laravel::config().section::<Site>().build.chars().take(7).collect();

    let status = if healthy {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    let body = json!({
        "status": if healthy { "ok" } else { "degraded" },
        "build": build,
        "checks": { "database": database, "cache": cache },
    });

    (status, Json(body)).into_response()
}
