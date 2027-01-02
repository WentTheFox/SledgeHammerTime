use laravel::http::{Next, middleware};
use laravel::prelude::*;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::config::site::Site;

/// Only the API server calls the internal endpoints, and it proves it with a shared secret.
///
/// A wrong secret is a 403 and not a 401, because the API server reads a 401 from the key endpoint as "this key is not
/// valid", and every key would look wrong with nothing to say why.
#[middleware]
pub async fn internal_service(request: Request, next: Next) -> Response {
    let secret = laravel::config().section::<Site>().internal_api_secret.clone();
    let Some(secret) = secret.filter(|secret| !secret.is_empty()) else {
        let message = json!({ "message": "INTERNAL_API_SECRET is missing in the .env file" });

        return (StatusCode::INTERNAL_SERVER_ERROR, Json(message)).into_response();
    };

    // Hashed first so the comparison takes as long for any guess
    let matches = request
        .bearer_token()
        .is_some_and(|presented| Sha256::digest(presented) == Sha256::digest(&secret));
    if !matches {
        return (StatusCode::FORBIDDEN, Json(json!({ "message": "Forbidden." }))).into_response();
    }

    next.run(request).await
}
