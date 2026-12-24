use std::collections::BTreeMap;

use laravel::auth::Auth;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::validation::{Field, RuleError, ValidRequest, ValidationRule};
use laravel_rust_i18n::laravel::translations;
use serde_json::{Value, json};

use crate::models::{
    BotCommand, BotCommandOption, BotCommandOptionChoice, BotCommandTranslation, BotTimezone, DiscordUser, User,
};
use crate::support::{bot_settings, locales};

pub async fn edit(auth: Auth<User>, request: Request) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        return Ok(super::auth::guest_redirect(&request).into_response());
    };

    let mut user_settings = Vec::new();
    for discord_user in user
        .discord_users()
        .order_by(DiscordUser::name.asc())
        .order_by(DiscordUser::id.asc())
        .get()
        .await?
    {
        user_settings.push(json!({
            "user": discord_user.for_display(),
            "settings": bot_settings::stored(&discord_user).await?,
        }));
    }

    Ok(inertia::render(
        "Settings/IndexComponent",
        props! {
            translations => translations(&["global", "actions", "botInfo", "botSettings", "timestampPicker"]),
            userSettings => user_settings,
            defaultSettings => bot_settings::defaults(),
            formatOptions => bot_settings::TIMESTAMP_FORMATS,
            columnsOptions => bot_settings::MESSAGE_COLUMNS,
            botTranslations => bot_translations(locales::for_request(&request)).await?,
        },
    )
    .into_response())
}

/// What the bot calls its commands, options and choices, so the form names them the way Discord does
async fn bot_translations(locale: &str) -> laravel::Result<Value> {
    let commands = BotCommand::query()
        .filter(BotCommand::name.is_in(["at", "at12"]))
        .get()
        .await?;
    let command_ids: Vec<i64> = commands.iter().map(|command| command.id).collect();
    let options = BotCommandOption::query()
        .filter(BotCommandOption::bot_command_id.is_in(&command_ids))
        .get()
        .await?;
    let option_ids: Vec<_> = options.iter().map(|option| option.id).collect();
    let choices = BotCommandOptionChoice::query()
        .filter(BotCommandOptionChoice::bot_command_option_id.is_in(&option_ids))
        .get()
        .await?;

    let route = locales::route_for_locale(locale).unwrap_or(locale);
    let candidates = [locale, &locale.replace('_', "-"), locales::crowdin_code(route)];
    let translations = BotCommandTranslation::query()
        .filter(BotCommandTranslation::command_id.is_in(&command_ids))
        .filter(BotCommandTranslation::locale.is_in(candidates))
        .filter(BotCommandTranslation::field.eq("name"))
        .get()
        .await?;

    let mut names = json!({
        "atCommandName": "at",
        "at12CommandName": "at12",
        "hourOptionName": "hour",
        "minuteOptionName": "minute",
        "secondOptionName": "second",
    });
    let mut format_choices = serde_json::Map::new();
    let mut columns_choices = serde_json::Map::new();

    let choices_of = |choice: &BotCommandOptionChoice| {
        let option = options
            .iter()
            .find(|option| option.id == choice.bot_command_option_id)?;
        Some((option.name.clone(), choice.value.as_str()?.to_owned()))
    };
    // The names the bot registered, which a translation into the visitor's language then replaces
    for choice in &choices {
        match choices_of(choice) {
            Some((option, value)) if option == "format" => {
                format_choices.entry(value).or_insert(json!(choice.name));
            }
            Some((option, value)) if option == "columns" => {
                columns_choices.entry(value).or_insert(json!(choice.name));
            }
            _ => {}
        }
    }

    for translation in &translations {
        let Some(option_id) = translation.option_id else {
            if let Some(command) = commands.iter().find(|command| command.id == translation.command_id) {
                names[format!("{}CommandName", command.name)] = json!(translation.value);
            }
            continue;
        };
        let Some(option) = options.iter().find(|option| option.id == option_id) else {
            continue;
        };

        match translation.choice_id {
            None if matches!(option.name.as_str(), "hour" | "minute" | "second") => {
                names[format!("{}OptionName", option.name)] = json!(translation.value);
            }
            Some(choice_id) => {
                let Some((option, value)) = choices
                    .iter()
                    .find(|choice| choice.id == choice_id)
                    .and_then(choices_of)
                else {
                    continue;
                };
                match option.as_str() {
                    "format" => {
                        format_choices.insert(value, json!(translation.value));
                    }
                    "columns" => {
                        columns_choices.insert(value, json!(translation.value));
                    }
                    _ => {}
                }
            }
            None => {}
        }
    }

    names["formatOptionChoices"] = format_choices.into();
    names["columnsOptionChoices"] = columns_choices.into();

    Ok(names)
}

/// A UTC offset such as `GMT+05:30`, or the name of a time zone
struct Timezone;

impl ValidationRule for Timezone {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let name = field.value.and_then(|value| value.as_str());
        let known_to_the_bot = match name {
            Some(name) => BotTimezone::first_where(BotTimezone::name.eq(name))
                .await
                .ok()
                .flatten()
                .is_some(),
            None => false,
        };
        let valid =
            known_to_the_bot || name.is_some_and(|name| is_utc_offset(name) || laravel::now().in_tz(name).is_ok());

        if valid {
            Ok(())
        } else {
            Err(field.reject("The :attribute field must be a valid timezone."))
        }
    }
}

fn is_utc_offset(value: &str) -> bool {
    let rest = value.trim_matches('"');
    let rest = rest.strip_prefix("Etc/").unwrap_or(rest);
    let rest = rest
        .get(..3)
        .filter(|prefix| matches!(prefix.to_ascii_uppercase().as_str(), "GMT" | "UTC"))
        .map_or(rest, |_| &rest[3..]);
    let rest = rest.strip_prefix('+').unwrap_or(rest);
    let rest = rest.strip_prefix('-').unwrap_or(rest);
    let (hours, minutes) = rest.split_once(':').unwrap_or((rest, "00"));

    !hours.is_empty()
        && hours.len() <= 2
        && hours.chars().all(|c| c.is_ascii_digit())
        && minutes.len() == 2
        && minutes.chars().all(|c| c.is_ascii_digit())
}

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct BotSettings {
    #[validate(Timezone)]
    pub timezone: Option<String>,
    #[validate(one_of(["default", "d", "f", "t", "D", "F", "s", "S", "R", "T"]))]
    pub format: Option<String>,
    pub format_minimal_reply: Option<bool>,
    pub ephemeral: Option<bool>,
    pub header: Option<bool>,
    pub bold_preview: Option<bool>,
    pub telemetry: Option<bool>,
    #[validate(one_of(["default", "both", "preview", "syntax"]))]
    pub columns: Option<String>,
    #[validate(min_value(0), max_value(23))]
    pub default_at_hour: Option<i64>,
    #[validate(min_value(1), max_value(12))]
    pub default_at12_hour: Option<i64>,
    #[validate(min_value(0), max_value(59))]
    pub default_at_minute: Option<i64>,
    #[validate(min_value(0), max_value(59))]
    pub default_at_second: Option<i64>,
}

pub async fn update(
    Params(discord_user_id): Params<i64>,
    auth: Auth<User>,
    input: ValidRequest<BotSettings>,
) -> laravel::Result<Redirect> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(401);
    };
    let (form, request) = input.into_parts();
    let Some(discord_user) =
        DiscordUser::first_where(DiscordUser::id.eq(discord_user_id) & DiscordUser::user_id.eq(user.id)).await?
    else {
        laravel::abort!(404);
    };

    let desired: BTreeMap<&'static str, Value> = [
        ("timezone", json!(form.timezone)),
        ("format", json!(form.format)),
        ("formatMinimalReply", json!(form.format_minimal_reply)),
        ("ephemeral", json!(form.ephemeral)),
        ("header", json!(form.header)),
        ("boldPreview", json!(form.bold_preview)),
        ("telemetry", json!(form.telemetry)),
        ("columns", json!(form.columns)),
        ("defaultAtHour", json!(form.default_at_hour)),
        ("defaultAt12Hour", json!(form.default_at12_hour)),
        ("defaultAtMinute", json!(form.default_at_minute)),
        ("defaultAtSecond", json!(form.default_at_second)),
    ]
    .into();

    bot_settings::replace(&discord_user, desired).await?;

    let route = locales::url_segment_for_request(&request);
    Ok(Redirect::to(format!("/{route}/settings")))
}
