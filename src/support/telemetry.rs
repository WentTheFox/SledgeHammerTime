use laravel::model::create;
use serde_json::{Value, json};

use crate::models::{BotCommand, BotCommandOption, TelemetryCommandExecution, TelemetryCommandOptionUse};
use crate::support::locales;

pub const DISCORD_BOT: &str = "discord-bot";
pub const SOURCES: [&str; 3] = [DISCORD_BOT, "api", "mcp"];

/// Records one run of a command with the options that were used, and describes it for the reply
pub async fn record(
    command: &BotCommand,
    option_names: &[String],
    source: &str,
    locale: &str,
) -> laravel::Result<Value> {
    create!(TelemetryCommandExecution {
        bot_command_id: command.id,
        source: source,
        created_at: laravel::now().timestamp(),
    })
    .await?;

    for name in option_names {
        let option = BotCommandOption::first_where(
            BotCommandOption::bot_command_id.eq(command.id)
                & BotCommandOption::name.eq(name.as_str())
                & BotCommandOption::deleted_at.is_null(),
        )
        .await?;
        if let Some(option) = option {
            create!(TelemetryCommandOptionUse {
                bot_command_option_id: option.id,
                source: source,
                created_at: laravel::now().timestamp(),
            })
            .await?;
        }
    }

    // Counts every source, so a command's run count is the same wherever it is shown
    let run = TelemetryCommandExecution::query()
        .filter(TelemetryCommandExecution::bot_command_id.eq(command.id))
        .count()
        .await?;
    let language = locales::current_route(locale)
        .or_else(|| locales::is_route(locale).then_some(locale))
        .unwrap_or(locales::FALLBACK_ROUTE);
    let base = laravel::config().app.url.trim_end_matches('/').to_owned();

    Ok(json!({
        "executionNumber": run,
        "privacyPolicyUrl": format!("{base}/{language}/legal#telemetry-statistics"),
        "commandName": command.name,
        "commandId": command.id.to_string(),
    }))
}
