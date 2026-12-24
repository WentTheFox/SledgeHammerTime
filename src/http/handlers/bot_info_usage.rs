use laravel::prelude::*;
use laravel::validation::Validate;
use serde_json::Value;

use crate::models::{COMMAND_SOURCE_TYPE, OPTION_SOURCE_TYPE, TelemetryUsage};

/// Query values are read leniently, then checked with the same required/enum rules as the app's FormRequest.
#[laravel::query]
struct UsageQuery {
    id: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
}

#[derive(Validate)]
struct UsageInput {
    #[validate(required)]
    id: Option<String>,
    #[validate(one_of(["command", "option"]))]
    kind: Option<String>,
}

/// The daily usage of one command or option, for the graph that appears when someone looks at its badge
pub async fn show(request: Request) -> laravel::Result<Json<Vec<Value>>> {
    let query = request.query::<UsageQuery>().await?;
    let input = UsageInput {
        id: query.id,
        kind: query.kind,
    };
    input.validate().await?;

    let id = input.id.unwrap_or_default();
    let source_type = match input.kind.as_deref() {
        Some("option") => OPTION_SOURCE_TYPE,
        _ => COMMAND_SOURCE_TYPE,
    };
    let usage = TelemetryUsage::query()
        .filter(TelemetryUsage::source_id.eq(id.as_str()) & TelemetryUsage::source_type.eq(source_type))
        .order_by(TelemetryUsage::date.asc())
        .get()
        .await?;

    Ok(Json(usage.iter().map(TelemetryUsage::for_display).collect()))
}
