use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::http::client;
use laravel::model::{create, update};
use serde_json::Value;

use super::bot_token::console_user;
use crate::config::services::DiscordBot;
use crate::models::{CrowdinUser, TranslationCreditOverride};
use crate::support::crowdin;
use crate::support::env_file::write_value;

/// Import the credit overrides of the languages from lang/config/languages.json, as approved by the console user
#[command("crowdin:import-overrides")]
async fn import_overrides(
    console: &mut Console,
    /// The file to read, relative to the application
    #[arg(long, default_value = "lang/config/languages.json")]
    path: String,
) -> laravel::Result<u8> {
    let file = laravel::config().app.base_path.join(&path);
    let Ok(content) = std::fs::read_to_string(&file) else {
        console.error(format!("Config file not found: {}", file.display()));

        return Ok(1);
    };
    let Ok(config) = serde_json::from_str::<Value>(&content) else {
        console.error("Invalid JSON in the config file");

        return Ok(1);
    };
    let Some(languages) = config["languages"].as_object() else {
        console.error("Invalid config format: languages key not found or not an object");

        return Ok(1);
    };

    let console_user = console_user().await?;
    let (mut processed, mut skipped) = (0, 0);

    for (language, data) in languages {
        let Some(overrides) = data["creditOverrides"].as_object() else {
            continue;
        };
        // The Crowdin locale code is what the database stores
        let language_code = data["crowdinLocale"].as_str().unwrap_or(language);

        for (crowdin_user_id, change) in overrides {
            let crowdin_user_id: i64 = crowdin_user_id.parse().unwrap_or_default();

            if CrowdinUser::find(crowdin_user_id).await?.is_none() {
                console.warn(format!(
                    "Crowdin user {crowdin_user_id} not found in database, skipping"
                ));
                skipped += 1;

                continue;
            }

            // A null hides the translator, an object overrides what it names
            let hide = change.is_null();
            let given = |name: &str| change[name].as_str().map(str::to_owned);
            let existing = TranslationCreditOverride::first_where(
                TranslationCreditOverride::crowdin_user_id.eq(crowdin_user_id)
                    & TranslationCreditOverride::language_code.eq(language_code),
            )
            .await?;

            let (display_name, avatar_url, url) = if hide {
                (None, None, None)
            } else {
                let kept = |column: Option<String>, wanted: Option<String>| wanted.or(column);
                let old = existing.as_ref();

                (
                    kept(old.and_then(|row| row.display_name.clone()), given("displayName")),
                    kept(old.and_then(|row| row.avatar_url.clone()), given("avatarUrl")),
                    kept(old.and_then(|row| row.url.clone()), given("url")),
                )
            };
            let (approved_by, approved_at) = (Some(console_user.id), Some(laravel::now().timestamp()));
            if hide || existing.as_ref().is_some_and(|row| row.hide) {
                crowdin::set_credit_hidden(crowdin_user_id, language_code, hide).await?;
            }

            match existing {
                Some(mut row) => {
                    update!(row {
                        created_by: console_user.id,
                        approved_by,
                        approved_at,
                        hide,
                        display_name,
                        avatar_url,
                        url
                    })
                    .await?;
                }
                None => {
                    create!(TranslationCreditOverride {
                        crowdin_user_id,
                        language_code,
                        created_by: console_user.id,
                        approved_by,
                        approved_at,
                        hide,
                        display_name,
                        avatar_url,
                        url,
                    })
                    .await?;
                }
            }
            processed += 1;
        }
    }

    console.info(format!(
        "Successfully imported credit overrides:\n  Processed: {processed}\n  Skipped: {skipped}"
    ));

    Ok(0)
}

/// Register a Discord webhook for credit override notifications in a channel and save its URL to .env
#[command("discord:register-credits-webhook")]
async fn register_credits_webhook(
    console: &mut Console,
    discord: Section<DiscordBot>,
    /// The Discord channel ID to create the webhook in
    channel: String,
    /// Display name for the webhook
    #[arg(long, default_value = "Credit Override Notifications")]
    name: String,
    /// The environment file to write the URL to, relative to the application
    #[arg(long, default_value = ".env")]
    env_file: String,
) -> laravel::Result<u8> {
    let Some(token) = &discord.token else {
        console.error("DISCORD_BOT_TOKEN is not set.");

        return Ok(1);
    };

    console.info(format!("Creating webhook in channel {channel}..."));

    let response = client::post(format!("{}/channels/{channel}/webhooks", discord.base_url))
        .header("authorization", format!("Bot {token}"))
        .json(serde_json::json!({ "name": name }))
        .await?;

    if !response.successful() {
        console.error(format!(
            "Discord API returned HTTP {}: {}",
            response.status(),
            response.text()
        ));

        return Ok(1);
    }

    let webhook: Value = response.json()?;
    let url = format!(
        "https://discord.com/api/webhooks/{}/{}",
        webhook["id"].as_str().unwrap_or_default(),
        webhook["token"].as_str().unwrap_or_default()
    );
    write_value(
        &laravel::config().app.base_path.join(env_file),
        "DISCORD_CREDITS_WEBHOOK_URL",
        &url,
    )?;

    console.info(format!("Webhook registered successfully.\nURL: {url}"));

    Ok(0)
}
