use laravel::prelude::*;
use serde_json::json;

pub async fn version() -> Json<serde_json::Value> {
    Json(json!({ "laravel": laravel::VERSION }))
}

/// Read twice: the client's clock offset needs both when the request arrived and when the response left
pub async fn ntp() -> Json<serde_json::Value> {
    let request_ts = laravel::now().timestamp().as_millisecond();

    Json(json!({ "requestTs": request_ts, "responseTs": laravel::now().timestamp().as_millisecond() }))
}
