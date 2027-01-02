use std::collections::BTreeMap;

use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::{Value, json};

use crate::http::handlers::settings::BotSettings;
use crate::models::{BotCommand, DiscordUser};
use crate::support::{api_keys, bot_settings, telemetry};

#[laravel::input]
#[validate(anyone)]
pub struct KeyToCheck {
    #[validate(required, max_length(255))]
    token: String,
}

pub async fn validate_key(Valid(form): Valid<KeyToCheck>) -> laravel::Result<Response> {
    Ok(match api_keys::validate(&form.token).await? {
        Some(key) => Json(key).into_response(),
        None => (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "message": "Unknown, expired or revoked key." })),
        )
            .into_response(),
    })
}

/// Changes the settings the request names, and answers with all of them. A null puts a setting back to its default.
pub async fn update_settings(
    Params(discord_user_id): Params<i64>,
    input: ValidRequest<BotSettings>,
) -> laravel::Result<Response> {
    let Some(discord_user) = DiscordUser::first_where(DiscordUser::id.eq(discord_user_id)).await? else {
        return Ok((
            StatusCode::NOT_FOUND,
            Json(json!({ "message": "Unknown Discord account." })),
        )
            .into_response());
    };

    let (_, request) = input.into_parts();
    let body: Value = request.json()?;
    let patch: BTreeMap<&'static str, Value> = bot_settings::NAMES
        .iter()
        .filter_map(|name| body.get(name).map(|value| (*name, value.clone())))
        .collect();
    bot_settings::patch(&discord_user, patch).await?;

    Ok(Json(bot_settings::with_defaults(discord_user_id).await?).into_response())
}

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct Execution {
    #[validate(required, min_length(1), max_length(32))]
    command_name: String,
    #[validate(required, min_length(1), max_length(10))]
    locale: String,
    #[validate(one_of(["discord-bot", "api", "mcp"]))]
    source: String,
    #[validate(max_items(25))]
    options: Option<Vec<UsedOption>>,
}

#[laravel::input]
pub struct UsedOption {
    #[validate(required, min_length(1), max_length(32))]
    name: String,
}

pub async fn command_telemetry(Valid(execution): Valid<Execution>) -> laravel::Result<Response> {
    let Some(command) = BotCommand::first_where(BotCommand::name.eq(execution.command_name.as_str())).await? else {
        return Ok((StatusCode::NOT_FOUND, Json(json!({ "message": "Unknown command." }))).into_response());
    };
    let names: Vec<_> = execution
        .options
        .unwrap_or_default()
        .into_iter()
        .map(|option| option.name)
        .collect();

    Ok(Json(telemetry::record(&command, &names, &execution.source, &execution.locale).await?).into_response())
}
