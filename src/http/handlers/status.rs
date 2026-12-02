use laravel::cache;
use laravel::prelude::*;
use serde_json::json;

use crate::config::site::Site;
use crate::models::FaqEntry;

/// What the post-deploy smoke test polls: which commit is running, and whether its dependencies answer
pub async fn show() -> (StatusCode, Json<serde_json::Value>) {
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

    (status, Json(body))
}
