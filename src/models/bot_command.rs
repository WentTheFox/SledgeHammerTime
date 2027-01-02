use laravel::model::{BelongsTo, HasMany, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

/// A slash or context menu command of the Discord app. Its ID is the one Discord gave it.
#[model(table = "bot_commands")]
pub struct BotCommand {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    #[column("type")]
    pub kind: i32,
    pub total_executions: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[has_many(foreign_key = "bot_command_id")]
    pub options: HasMany<BotCommandOption>,
}

#[model(table = "bot_command_options")]
pub struct BotCommandOption {
    #[key]
    pub id: Uuid,
    pub bot_command_id: i64,
    pub name: String,
    pub description: Option<String>,
    #[column("type")]
    pub kind: i32,
    #[default]
    pub required: bool,
    pub order: Option<i32>,
    pub min_value: Option<f64>,
    pub max_value: Option<f64>,
    pub min_length: Option<i32>,
    pub max_length: Option<i32>,
    pub total_uses: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to(foreign_key = "bot_command_id")]
    pub command: BelongsTo<BotCommand>,
}

#[model(table = "bot_command_option_choices")]
pub struct BotCommandOptionChoice {
    #[key]
    pub id: Uuid,
    pub bot_command_option_id: Uuid,
    pub value: serde_json::Value,
    pub name: String,
}

/// A name or description in another language, of a command, one of its options, or one of an option's choices
#[model(table = "bot_command_translations")]
pub struct BotCommandTranslation {
    #[key]
    pub id: Uuid,
    pub command_id: i64,
    pub option_id: Option<Uuid>,
    pub choice_id: Option<Uuid>,
    pub locale: String,
    pub field: String,
    pub value: String,
}

/// A time zone name the bot accepts, beyond the ones the system knows
#[model(table = "bot_timezones")]
pub struct BotTimezone {
    #[key]
    pub id: Uuid,
    pub name: String,
}
