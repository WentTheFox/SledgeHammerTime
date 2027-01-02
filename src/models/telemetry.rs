use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

/// The morph types the PHP app stores on usage rows
pub const COMMAND_SOURCE_TYPE: &str = "App\\Models\\BotCommand";
pub const OPTION_SOURCE_TYPE: &str = "App\\Models\\BotCommandOption";

/// How often a command was run, or an option used, on a day. What was recorded before there were sources belongs to the bot.
#[model(table = "telemetry_usage")]
pub struct TelemetryUsage {
    #[key]
    pub id: Uuid,
    pub source_type: String,
    pub source_id: String,
    #[default]
    pub source: String,
    pub date: Date,
    pub value: i32,
}

impl TelemetryUsage {
    pub fn for_display(&self) -> serde_json::Value {
        serde_json::json!({ "date": self.date.to_string(), "value": self.value, "source": self.source })
    }
}

/// A webhook call from Discord that the bot answered. A fresh row is one request, and its averages are its own duration.
#[model(table = "webhook_deliveries")]
pub struct WebhookDelivery {
    #[key]
    pub id: Uuid,
    pub occurred_at: Timestamp,
    #[default]
    pub request_count: i32,
    #[default]
    pub error_count: i32,
    pub avg_duration_ms: Decimal,
    pub p95_duration_ms: Decimal,
}

#[model(table = "telemetry_command_executions")]
pub struct TelemetryCommandExecution {
    #[key]
    pub id: Uuid,
    pub bot_command_id: i64,
    #[default]
    pub source: String,
    pub created_at: Timestamp,
}

#[model(table = "telemetry_command_option_uses")]
pub struct TelemetryCommandOptionUse {
    #[key]
    pub id: Uuid,
    pub bot_command_option_id: Uuid,
    #[default]
    pub source: String,
    pub created_at: Timestamp,
}

/// Visits of a page on a day. A fresh row is one visit, and compressing a day sums its rows.
#[model(table = "page_views")]
pub struct PageView {
    #[key]
    pub id: Uuid,
    pub route_name: Option<String>,
    pub locale: Option<String>,
    #[default]
    pub amount: i64,
    pub date: Date,
    #[default]
    pub is_crawler: bool,
}
