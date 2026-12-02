use std::time::Duration;

use laravel::cache;
use laravel::http::client;
use serde_json::Value;

use crate::config::site::Site;

const CACHE_KEY: &str = "public-api-openapi";
const FAILED_KEY: &str = "public-api-openapi-failed";

/// The OpenAPI document of the API server, which is `None` while that server can not be reached, so the page links to its own
/// reference instead
pub async fn get() -> Option<Value> {
    if let Ok(Some(spec)) = cache::get::<Value>(CACHE_KEY).await {
        return Some(spec);
    }
    if cache::has(FAILED_KEY).await.unwrap_or(false) {
        return None;
    }

    match fetch().await {
        Some(spec) => {
            let _ = cache::put(CACHE_KEY, &spec, Duration::from_secs(600)).await;
            Some(spec)
        }
        None => {
            let _ = cache::put(FAILED_KEY, &true, Duration::from_secs(60)).await;
            None
        }
    }
}

async fn fetch() -> Option<Value> {
    let base = laravel::config().section::<Site>().public_api_url.clone();
    let url = format!("{}/generated/api-docs.json", base.trim_end_matches('/'));

    let response = client::get(&url)
        .timeout(Duration::from_secs(3))
        .ensure_successful()
        .await;
    let spec: Value = match response.and_then(|response| response.json()) {
        Ok(spec) => spec,
        Err(error) => {
            tracing::warn!(%error, url, "could not fetch the OpenAPI document of the public API");
            return None;
        }
    };

    spec.get("paths").is_some_and(Value::is_object).then_some(spec)
}
