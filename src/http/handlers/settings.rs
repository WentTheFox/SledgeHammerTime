use std::collections::BTreeMap;

use laravel::auth::Auth;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::validation::{Field, RuleError, ValidationRule};
use laravel_rust_i18n::laravel::translator;
use serde_json::{Value, json};

use crate::models::{BotTimezone, DiscordUser, User};
use crate::support::{bot_settings, locales};

pub async fn edit(auth: Auth<User>, request: Request) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        return Ok(Redirect::to("/oauth/redirect/discord").into_response());
    };

    let mut user_settings = Vec::new();
    for discord_user in user.discord_users().get().await? {
        user_settings.push(json!({
            "user": discord_user.for_display(),
            "settings": bot_settings::stored(&discord_user).await?,
        }));
    }

    let locale = locales::for_request(&request);

    Ok(inertia::render(
        "Settings/IndexComponent",
        props! {
            translations => translator().namespaces(locale, &["global", "actions", "botInfo", "botSettings", "timestampPicker"]),
            userSettings => user_settings,
            defaultSettings => bot_settings::defaults(),
            formatOptions => bot_settings::TIMESTAMP_FORMATS,
            columnsOptions => bot_settings::MESSAGE_COLUMNS,
            botTranslations => json!({
                "atCommandName": "at",
                "at12CommandName": "at12",
                "hourOptionName": "hour",
                "minuteOptionName": "minute",
                "secondOptionName": "second",
                "formatOptionChoices": {},
                "columnsOptionChoices": {},
            }),
        },
    )
    .into_response())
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
    #[validate(one_of("default", "d", "f", "t", "D", "F", "s", "S", "R", "T"))]
    pub format: Option<String>,
    pub format_minimal_reply: Option<bool>,
    pub ephemeral: Option<bool>,
    pub header: Option<bool>,
    pub bold_preview: Option<bool>,
    pub telemetry: Option<bool>,
    #[validate(one_of("default", "both", "preview", "syntax"))]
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
    Valid(form): Valid<BotSettings>,
) -> laravel::Result<Redirect> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(401);
    };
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

    Ok(Redirect::to("/settings"))
}
