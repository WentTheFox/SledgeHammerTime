use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    // Read twice: the client's clock offset needs both when the request arrived and when the response left
    route.get("/ntp", async || {
        let request_ts = laravel::now().timestamp().as_millisecond();
        Json(json!({ "requestTs": request_ts, "responseTs": laravel::now().timestamp().as_millisecond() }))
    });
}
