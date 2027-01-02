use laravel::prelude::*;
use serde_json::Value;

use crate::support::crowdin;

/// A language's translation progress and credits, which the cached pages ask for to stay current.
/// An unknown language has no credits and no progress, which is an empty answer rather than an error.
pub async fn show(Params(language): Params<String>) -> laravel::Result<Json<Value>> {
    Ok(Json(crowdin::locale_data(&language).await?))
}
