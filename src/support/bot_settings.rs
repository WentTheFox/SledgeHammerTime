use std::collections::BTreeMap;

use laravel::model::create;
use serde_json::{Value, json};

use crate::models::{DiscordUser, Setting};

pub const TIMESTAMP_FORMATS: [&str; 10] = ["default", "d", "f", "t", "D", "F", "s", "S", "R", "T"];
pub const MESSAGE_COLUMNS: [&str; 4] = ["default", "both", "preview", "syntax"];

/// The settings the bot knows, under the names the frontend and the bot use
pub const NAMES: [&str; 12] = [
    "timezone",
    "format",
    "formatMinimalReply",
    "ephemeral",
    "header",
    "boldPreview",
    "telemetry",
    "columns",
    "defaultAtHour",
    "defaultAt12Hour",
    "defaultAtMinute",
    "defaultAtSecond",
];

/// What the bot does when a setting is not stored. The form shows the choice `format` and `columns` start from.
pub fn default_value(name: &str, editing: bool) -> Value {
    match name {
        "format" | "columns" if editing => json!("default"),
        "format" | "columns" => Value::Null,
        "ephemeral" | "header" | "boldPreview" | "formatMinimalReply" | "telemetry" => json!(true),
        "timezone" => json!("GMT"),
        "defaultAtSecond" => json!(0),
        _ => Value::Null,
    }
}

pub fn defaults() -> Value {
    NAMES
        .iter()
        .map(|name| ((*name).to_owned(), default_value(name, false)))
        .collect::<serde_json::Map<_, _>>()
        .into()
}

/// What the bot acts on: the account's own settings over the defaults. An account the bot has never seen has none of its own.
pub async fn with_defaults(discord_user_id: i64) -> laravel::Result<Value> {
    let mut settings = defaults();
    if let Some(discord_user) = DiscordUser::first_where(DiscordUser::id.eq(discord_user_id)).await? {
        for (name, value) in stored(&discord_user).await? {
            settings[name] = value;
        }
    }

    Ok(settings)
}

/// Stored settings by name, for one Discord user
pub async fn stored(discord_user: &DiscordUser) -> laravel::Result<BTreeMap<String, Value>> {
    let rows = Setting::query()
        .filter(Setting::discord_user_id.eq(discord_user.id))
        .get()
        .await?;

    Ok(rows.into_iter().map(|row| (row.setting, row.value)).collect())
}

/// A setting that says what the default says, or nothing, is not worth a row. The three that can be switched off on purpose
/// are kept, since the bot treats "never saved" differently from "saved as on".
fn is_worth_storing(name: &str, value: &Value) -> bool {
    match name {
        _ if value.is_null() => false,
        "header" | "ephemeral" | "boldPreview" => true,
        _ => *value != default_value(name, true),
    }
}

/// Makes the stored settings exactly `desired`
pub async fn replace(discord_user: &DiscordUser, desired: BTreeMap<&'static str, Value>) -> laravel::Result<()> {
    let existing = Setting::query()
        .filter(Setting::discord_user_id.eq(discord_user.id))
        .get()
        .await?;

    for row in existing {
        match desired
            .get(row.setting.as_str())
            .filter(|value| is_worth_storing(&row.setting, value))
        {
            Some(value) => {
                let mut row = row;
                let value = value.clone();
                laravel::model::update!(row { value }).await?;
            }
            None => row.delete().await?,
        }
    }

    let stored = stored(discord_user).await?;
    for (name, value) in desired {
        if !stored.contains_key(name) && is_worth_storing(name, &value) {
            create!(Setting {
                setting: name,
                value,
                discord_user_id: discord_user.id
            })
            .await?;
        }
    }

    Ok(())
}

/// Changes only the settings `patch` names, where a null puts one back to its default
pub async fn patch(discord_user: &DiscordUser, patch: BTreeMap<&'static str, Value>) -> laravel::Result<()> {
    let mut desired: BTreeMap<&'static str, Value> = BTreeMap::new();
    for (name, value) in stored(discord_user).await? {
        if let Some(name) = NAMES.iter().find(|known| **known == name) {
            desired.insert(name, value);
        }
    }
    desired.extend(patch);

    replace(discord_user, desired).await
}
