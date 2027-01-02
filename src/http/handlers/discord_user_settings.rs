use laravel::prelude::*;
use serde_json::Value;

use crate::support::bot_settings;

/// The settings the bot acts on for a Discord account
pub async fn show(Params(discord_user_id): Params<i64>) -> laravel::Result<Json<Value>> {
    Ok(Json(bot_settings::with_defaults(discord_user_id).await?))
}
