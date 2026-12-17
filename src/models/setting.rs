use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

/// One of the bot's settings for a Discord user
#[model]
pub struct Setting {
    #[key]
    pub id: Uuid,
    pub setting: String,
    pub value: serde_json::Value,
    pub discord_user_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
