use std::collections::HashMap;

use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel_rust_i18n::laravel::translator;
use serde_json::{Value, json};

use crate::config::site::Site;
use crate::http::handlers::webhook_delivery_stats::WINDOW_HOURS;
use crate::models::{BotCommand, BotCommandOption, BotCommandOptionChoice, BotCommandTranslation};
use crate::support::locales;

/// What the Discord app can do, as the bot reported it. Ids are sent as text, because Discord's do not fit a JavaScript number.
pub async fn show(site: Section<Site>, request: Request) -> laravel::Result<Page> {
    let locale = locales::for_request(&request);

    Ok(inertia::render(
        "BotInfo/IndexComponent",
        props! {
            translations => translator().namespaces(locale, &["global", "actions", "botInfo", "timestampPicker", "addApp"]),
            discordAppId => site.discord_client_id.clone(),
            commands => commands().await?,
            commandTranslations => command_translations(locale).await?,
            webhookDeliveryStatsWindowHours => WINDOW_HOURS,
        },
    ))
}

/// Most used first, the commands nobody ran yet last
async fn commands() -> laravel::Result<Vec<Value>> {
    let mut commands = BotCommand::query()
        .filter(BotCommand::deleted_at.is_null())
        .get()
        .await?;
    commands.sort_by(|a, b| {
        a.kind
            .cmp(&b.kind)
            .then(a.total_executions.is_none().cmp(&b.total_executions.is_none()))
            .then(b.total_executions.cmp(&a.total_executions))
            .then_with(|| a.name.cmp(&b.name))
    });

    let command_ids: Vec<i64> = commands.iter().map(|command| command.id).collect();
    let mut options = BotCommandOption::query()
        .filter(BotCommandOption::bot_command_id.is_in(&command_ids))
        .get()
        .await?;
    options.sort_by_key(|option| option.order.unwrap_or(i32::MAX));

    let option_ids: Vec<_> = options.iter().map(|option| option.id).collect();
    let mut choices_by_option: HashMap<_, Vec<Value>> = HashMap::new();
    for choice in BotCommandOptionChoice::query()
        .filter(BotCommandOptionChoice::bot_command_option_id.is_in(&option_ids))
        .get()
        .await?
    {
        choices_by_option
            .entry(choice.bot_command_option_id)
            .or_default()
            .push(choice_for_display(&choice));
    }

    let mut options_by_command: HashMap<i64, Vec<Value>> = HashMap::new();
    for option in &options {
        let choices = choices_by_option.remove(&option.id).unwrap_or_default();
        options_by_command
            .entry(option.bot_command_id)
            .or_default()
            .push(option_for_display(option, choices));
    }

    Ok(commands
        .iter()
        .map(|command| {
            json!({
                "id": command.id.to_string(),
                "name": command.name,
                "description": command.description,
                "type": command.kind,
                "total_executions": command.total_executions,
                "options": options_by_command.remove(&command.id).unwrap_or_default(),
            })
        })
        .collect())
}

fn option_for_display(option: &BotCommandOption, choices: Vec<Value>) -> Value {
    json!({
        "id": option.id.to_string(),
        "name": option.name,
        "description": option.description,
        "type": option.kind,
        "required": option.required,
        "min_value": option.min_value,
        "max_value": option.max_value,
        "min_length": option.min_length,
        "max_length": option.max_length,
        "choices": choices,
        "total_uses": option.total_uses,
        "deleted_at": option.deleted_at.map(|deleted_at| deleted_at.to_string()),
    })
}

fn choice_for_display(choice: &BotCommandOptionChoice) -> Value {
    json!({ "id": choice.id.to_string(), "name": choice.name, "value": choice.value })
}

/// The bot stores Discord's locale codes, which differ from the site's for a few languages (`pt-BR`, `es-ES`, `no`)
async fn command_translations(locale: &str) -> laravel::Result<Vec<Value>> {
    let route = locales::route_for_locale(locale).unwrap_or(locale);
    let candidates = [locale, &locale.replace('_', "-"), locales::crowdin_code(route)];

    Ok(BotCommandTranslation::query()
        .filter(BotCommandTranslation::locale.is_in(candidates))
        .get()
        .await?
        .iter()
        .map(|translation| {
            json!({
                "commandId": translation.command_id.to_string(),
                "optionId": translation.option_id.map(|id| id.to_string()),
                "choiceId": translation.choice_id.map(|id| id.to_string()),
                "locale": translation.locale,
                "field": translation.field,
                "value": translation.value,
            })
        })
        .collect())
}
