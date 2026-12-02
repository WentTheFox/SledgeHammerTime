use laravel::model::model;
use laravel::time::Timestamp;

/// One of the bot's settings for a Discord user
#[model]
pub struct Setting {
    pub id: i64,
    pub setting: String,
    pub value: serde_json::Value,
    pub discord_user_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
