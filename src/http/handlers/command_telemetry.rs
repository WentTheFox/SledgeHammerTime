use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{BotCommand, BotCommandOption, TelemetryCommandExecution, TelemetryCommandOptionUse};
use crate::support::locales;

const DISCORD_BOT: &str = "discord-bot";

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

    create!(TelemetryCommandExecution {
        bot_command_id: command.id,
        source: DISCORD_BOT,
        created_at: laravel::now().timestamp(),
    })
    .await?;

    for used in execution.options.unwrap_or_default() {
        let option = BotCommandOption::first_where(
            BotCommandOption::bot_command_id.eq(command.id)
                & BotCommandOption::name.eq(used.name.as_str())
                & BotCommandOption::deleted_at.is_null(),
        )
        .await?;
        if let Some(option) = option {
            create!(TelemetryCommandOptionUse {
                bot_command_option_id: option.id,
                source: DISCORD_BOT,
                created_at: laravel::now().timestamp(),
            })
            .await?;
        }
    }

    let run = TelemetryCommandExecution::query()
        .filter(TelemetryCommandExecution::bot_command_id.eq(command.id))
        .count()
        .await?;

    Ok(Json(reply(&command, run, &execution.locale)).into_response())
}

fn reply(command: &BotCommand, run: u64, locale: &str) -> Value {
    let language = locales::current_route(locale)
        .or_else(|| locales::is_route(locale).then_some(locale))
        .unwrap_or(locales::FALLBACK_ROUTE);
    let base = laravel::config().app.url.trim_end_matches('/').to_owned();

    json!({
        "executionNumber": run,
        "privacyPolicyUrl": format!("{base}/{language}/legal#telemetry-statistics"),
        "commandName": command.name,
        "commandId": command.id.to_string(),
    })
}
