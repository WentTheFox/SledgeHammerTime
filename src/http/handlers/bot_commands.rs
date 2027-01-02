use std::collections::BTreeMap;

use laravel::model::{create, row, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::InvalidInput;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::models::{BotCommand, BotCommandOption, BotCommandOptionChoice, BotCommandTranslation};

type Localizations = BTreeMap<String, String>;

/// The framework turns empty input into `null`, which `validate` should see as the empty text it was
fn text<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    Option::<String>::deserialize(deserializer).map(Option::unwrap_or_default)
}

/// A command as Discord reports it back after the bot registered it
#[derive(Debug, Deserialize)]
pub struct CommandPayload {
    id: Value,
    #[serde(default, deserialize_with = "text")]
    name: String,
    #[serde(rename = "type")]
    kind: i32,
    description: Option<String>,
    name_localizations: Option<Localizations>,
    description_localizations: Option<Localizations>,
    options: Option<Vec<OptionPayload>>,
}

#[derive(Debug, Deserialize)]
pub struct OptionPayload {
    #[serde(default, deserialize_with = "text")]
    name: String,
    #[serde(rename = "type")]
    kind: i32,
    description: Option<String>,
    required: Option<bool>,
    min_value: Option<f64>,
    max_value: Option<f64>,
    min_length: Option<i32>,
    max_length: Option<i32>,
    name_localizations: Option<Localizations>,
    description_localizations: Option<Localizations>,
    choices: Option<Vec<ChoicePayload>>,
}

#[derive(Debug, Deserialize)]
pub struct ChoicePayload {
    #[serde(default, deserialize_with = "text")]
    name: String,
    value: Value,
    name_localizations: Option<Localizations>,
}

/// A translation waiting to be stored: where it belongs, and what it says
struct Pending {
    option_id: Option<Uuid>,
    choice_id: Option<Uuid>,
    locale: String,
    field: &'static str,
    value: String,
}

fn collect(
    pending: &mut Vec<Pending>,
    localizations: Option<Localizations>,
    field: &'static str,
    option_id: Option<Uuid>,
    choice_id: Option<Uuid>,
) {
    for (locale, value) in localizations.unwrap_or_default() {
        pending.push(Pending {
            option_id,
            choice_id,
            locale,
            field,
            value,
        });
    }
}

fn check_length(errors: &mut InvalidInput, field: String, value: &str, max: usize) {
    if value.is_empty() || value.chars().count() > max {
        errors.add(field, format!("Must be between 1 and {max} characters."));
    }
}

fn validate(commands: &[CommandPayload]) -> InvalidInput {
    let mut errors = InvalidInput::new();

    if commands.is_empty() {
        errors.add("commands", "At least one command is required.");
    }
    for (i, command) in commands.iter().enumerate() {
        check_length(&mut errors, format!("{i}.name"), &command.name, 32);
        if !matches!(command.kind, 1..=3) {
            errors.add(format!("{i}.type"), "Unknown command type.");
        }
        if command
            .id
            .as_str()
            .map_or(!command.id.is_number(), |id| id.parse::<i64>().is_err())
        {
            errors.add(format!("{i}.id"), "The ID must be numeric.");
        }
        let options = command.options.as_deref().unwrap_or_default();
        if options.len() > 25 {
            errors.add(format!("{i}.options"), "At most 25 options are allowed.");
        }
        for (o, option) in options.iter().enumerate() {
            check_length(&mut errors, format!("{i}.options.{o}.name"), &option.name, 32);
            if !matches!(option.kind, 1 | 3 | 4 | 5 | 10) {
                errors.add(format!("{i}.options.{o}.type"), "Unknown option type.");
            }
            let choices = option.choices.as_deref().unwrap_or_default();
            if choices.len() > 25 {
                errors.add(format!("{i}.options.{o}.choices"), "At most 25 choices are allowed.");
            }
            for (c, choice) in choices.iter().enumerate() {
                check_length(
                    &mut errors,
                    format!("{i}.options.{o}.choices.{c}.name"),
                    &choice.name,
                    32,
                );
                if !choice.value.is_string() && !choice.value.is_number() {
                    errors.add(
                        format!("{i}.options.{o}.choices.{c}.value"),
                        "A choice is text or a number.",
                    );
                }
            }
        }
    }

    errors
}

fn snowflake(id: &Value) -> i64 {
    id.as_i64()
        .or_else(|| id.as_str().and_then(|id| id.parse().ok()))
        .unwrap_or_default()
}

/// The bot reports the commands it registered, with their options, choices and translations
pub async fn update(request: Request) -> laravel::Result<Json<Value>> {
    let body: Value = request.json()?;
    let commands: Vec<CommandPayload> = serde_json::from_value(body)
        .map_err(|error| laravel::Error::msg(format!("The commands could not be read: {error}")))?;
    let errors = validate(&commands);
    if !errors.is_empty() {
        return Err(errors.into());
    }

    let mut saved = Vec::new();
    for payload in commands {
        saved.push(save_command(payload).await?);
    }
    crate::support::page_cache::forget("botInfo").await?;

    Ok(Json(Value::Array(saved)))
}

async fn save_command(payload: CommandPayload) -> laravel::Result<Value> {
    let id = snowflake(&payload.id);

    // Discord gives a command a new ID when it is registered again, and the name is what is unique
    if let Some(same_name) = BotCommand::first_where(BotCommand::name.eq(payload.name.as_str())).await?
        && same_name.id != id
    {
        same_name.delete().await?;
    }

    let command = match BotCommand::first_where(BotCommand::id.eq(id)).await? {
        Some(mut command) => {
            let (name, description, kind) = (payload.name.clone(), payload.description.clone(), payload.kind);
            update!(command {
                name,
                description,
                kind,
                deleted_at: None::<laravel::time::Timestamp>
            })
            .await?;
            command
        }
        None => {
            create!(BotCommand {
                id,
                name: payload.name.as_str(),
                description: payload.description.as_deref(),
                kind: payload.kind,
                ..
            })
            .await?
        }
    };

    let mut pending = Vec::new();
    collect(&mut pending, payload.name_localizations, "name", None, None);
    collect(
        &mut pending,
        payload.description_localizations,
        "description",
        None,
        None,
    );

    for (order, option) in payload.options.unwrap_or_default().into_iter().enumerate() {
        save_option(&command, option, order as i32, &mut pending).await?;
    }

    replace_translations(command.id, pending).await?;

    Ok(json!({ "id": command.id.to_string(), "name": command.name }))
}

/// Writes a command's translations again as a whole. There are thousands of them across the languages, so they go in
/// batches: one query each would take longer than a request is allowed to.
async fn replace_translations(command_id: i64, pending: Vec<Pending>) -> laravel::Result<()> {
    BotCommandTranslation::query()
        .filter(BotCommandTranslation::command_id.eq(command_id))
        .delete()
        .await?;

    for batch in pending.chunks(1000) {
        BotCommandTranslation::insert(batch.iter().map(|translation| {
            row!(BotCommandTranslation {
                command_id: command_id,
                option_id: translation.option_id,
                choice_id: translation.choice_id,
                locale: translation.locale.clone(),
                field: translation.field,
                value: translation.value.clone(),
            })
        }))
        .await?;
    }

    Ok(())
}

async fn save_option(
    command: &BotCommand,
    payload: OptionPayload,
    order: i32,
    pending: &mut Vec<Pending>,
) -> laravel::Result<()> {
    let existing = BotCommandOption::first_where(
        BotCommandOption::bot_command_id.eq(command.id)
            & BotCommandOption::name.eq(payload.name.as_str())
            & BotCommandOption::kind.eq(payload.kind),
    )
    .await?;
    let required = payload.required.unwrap_or(false);

    let option = match existing {
        Some(mut option) => {
            let (description, min_value, max_value, min_length, max_length) = (
                payload.description.clone(),
                payload.min_value,
                payload.max_value,
                payload.min_length,
                payload.max_length,
            );
            let order = Some(order);
            update!(option {
                description,
                required,
                order,
                min_value,
                max_value,
                min_length,
                max_length,
                deleted_at: None::<laravel::time::Timestamp>
            })
            .await?;
            option
        }
        None => {
            create!(BotCommandOption {
                bot_command_id: command.id,
                name: payload.name.as_str(),
                description: payload.description.as_deref(),
                kind: payload.kind,
                required,
                order: Some(order),
                min_value: payload.min_value,
                max_value: payload.max_value,
                min_length: payload.min_length,
                max_length: payload.max_length,
                ..
            })
            .await?
        }
    };

    // An option whose type changed leaves a row of the same name behind, which stops being shown
    for mut stale in BotCommandOption::query()
        .filter(
            BotCommandOption::bot_command_id.eq(command.id)
                & BotCommandOption::name.eq(payload.name.as_str())
                & BotCommandOption::id.ne(option.id)
                & BotCommandOption::deleted_at.is_null(),
        )
        .get()
        .await?
    {
        let deleted_at = Some(laravel::now());
        update!(stale { deleted_at }).await?;
    }

    collect(pending, payload.name_localizations, "name", Some(option.id), None);
    collect(
        pending,
        payload.description_localizations,
        "description",
        Some(option.id),
        None,
    );

    // Only options that take a typed value have choices
    if matches!(payload.kind, 3 | 4 | 10) {
        for choice in payload.choices.unwrap_or_default() {
            let row = match BotCommandOptionChoice::first_where(
                BotCommandOptionChoice::bot_command_option_id.eq(option.id)
                    & BotCommandOptionChoice::value.eq(choice.value.clone()),
            )
            .await?
            {
                Some(mut row) => {
                    let name = choice.name.clone();
                    update!(row { name }).await?;
                    row
                }
                None => {
                    create!(BotCommandOptionChoice {
                        bot_command_option_id: option.id,
                        value: choice.value.clone(),
                        name: choice.name.as_str(),
                        ..
                    })
                    .await?
                }
            };
            collect(
                pending,
                choice.name_localizations,
                "name",
                Some(option.id),
                Some(row.id),
            );
        }
    }

    Ok(())
}
