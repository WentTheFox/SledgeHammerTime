use laravel::prelude::*;
use serde_json::json;

use crate::models::BotCommand;
use crate::support::telemetry::{self, DISCORD_BOT};

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct Execution {
    #[validate(required, min_length(1), max_length(10))]
    locale: String,
    command_id: i64,
    #[validate(max_items(25))]
    options: Option<Vec<UsedOption>>,
}

#[laravel::input]
pub struct UsedOption {
    #[validate(required, min_length(1), max_length(32))]
    name: String,
}

/// The bot reports a command run, and answers with what it tells the person: which run this is, and where the statistics
/// are explained
pub async fn store(Valid(execution): Valid<Execution>) -> laravel::Result<Response> {
    let Some(command) = BotCommand::first_where(BotCommand::id.eq(execution.command_id)).await? else {
        return Ok((StatusCode::NOT_FOUND, Json(json!({ "message": "Unknown command" }))).into_response());
    };
    let names: Vec<_> = execution
        .options
        .unwrap_or_default()
        .into_iter()
        .map(|option| option.name)
        .collect();

    Ok(Json(telemetry::record(&command, &names, DISCORD_BOT, &execution.locale).await?).into_response())
}
