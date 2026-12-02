use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::TelemetryUsage;

#[derive(Clone, Copy, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Command,
    Option,
}

#[laravel::query]
pub struct UsageQuery {
    id: String,
    #[serde(rename = "type")]
    kind: Kind,
}

/// The daily usage of one command or option, for the graph that appears when someone looks at its badge
pub async fn show(Query(query): Query<UsageQuery>) -> laravel::Result<Json<Vec<Value>>> {
    let source_type = match query.kind {
        Kind::Command => "command",
        Kind::Option => "option",
    };
    let usage = TelemetryUsage::query()
        .filter(TelemetryUsage::source_id.eq(query.id.as_str()) & TelemetryUsage::source_type.eq(source_type))
        .order_by(TelemetryUsage::date.asc())
        .get()
        .await?;

    Ok(Json(usage.iter().map(TelemetryUsage::for_display).collect()))
}
