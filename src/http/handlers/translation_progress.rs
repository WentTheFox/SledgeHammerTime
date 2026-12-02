use laravel::prelude::*;
use serde_json::Value;

use crate::support::{crowdin, locales};

/// A language's translation progress and credits, which the cached pages ask for to stay current
pub async fn show(Params(language): Params<String>) -> laravel::Result<Json<Value>> {
    laravel::abort_unless(locales::is_route(&language), 404)?;

    Ok(Json(crowdin::locale_data(&language).await?))
}
