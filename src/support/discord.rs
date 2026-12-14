use laravel::auth::social::{self, Driver, Email, Profile, Token, Tokens};
use laravel::http::client;
use serde_json::Value;

/// The provider name for adding a Discord account to the person who is logged in, which has its own redirect URI
pub const DISCORD_LINK: &str = "discord-auth";

/// Signs people in with their Discord account, which is also what the bot's settings belong to
pub struct Discord;

impl Driver for Discord {
    fn authorize_url(&self) -> String {
        "https://discord.com/oauth2/authorize".to_owned()
    }

    fn token_url(&self) -> String {
        "https://discord.com/api/oauth2/token".to_owned()
    }

    fn scopes(&self) -> &[&str] {
        &["identify"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error> {
        let user: Value = client::get("https://discord.com/api/users/@me")
            .token(tokens.access_token())
            .ensure_successful()
            .await
            .and_then(|response| response.json())
            .map_err(|error| social::Error::Provider(error.to_string()))?;

        Ok(Profile {
            id: user["id"].as_str().unwrap_or_default().to_owned(),
            name: user["global_name"].as_str().map(str::to_owned),
            nickname: user["username"].as_str().map(str::to_owned),
            email: user["email"].as_str().map(|address| Email {
                address: address.to_owned(),
                verified: user["verified"] == true,
            }),
            avatar: None,
            raw: user,
        })
    }
}

/// Links a Crowdin account to the person who is logged in, so their translations can be credited
pub struct Crowdin;

impl Driver for Crowdin {
    fn authorize_url(&self) -> String {
        "https://accounts.crowdin.com/oauth/authorize".to_owned()
    }

    fn token_url(&self) -> String {
        "https://accounts.crowdin.com/oauth/token".to_owned()
    }

    fn scopes(&self) -> &[&str] {
        &["project.status"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error> {
        let response: Value = client::get("https://crowdin.com/api/v2/user")
            .token(tokens.access_token())
            .ensure_successful()
            .await
            .and_then(|response| response.json())
            .map_err(|error| social::Error::Provider(error.to_string()))?;
        let user = &response["data"];

        Ok(Profile {
            id: user["id"].as_i64().map(|id| id.to_string()).unwrap_or_default(),
            name: user["username"].as_str().map(str::to_owned),
            nickname: user["fullName"].as_str().map(str::to_owned),
            email: None,
            avatar: user["avatarUrl"].as_str().map(str::to_owned),
            raw: user.clone(),
        })
    }
}

/// Asks Discord who an account is and stores the answer, which also marks the row as freshly checked
pub async fn refresh_user_info(id: i64) -> laravel::Result<crate::models::DiscordUser> {
    use crate::config::services::DiscordBot;
    use crate::models::DiscordUser;
    use laravel::model::create;

    let config = laravel::config();
    let bot = config.section::<DiscordBot>();
    let user: Value = client::get(format!("{}/users/{id}", bot.base_url))
        .header(
            "authorization",
            format!("Bot {}", bot.token.as_deref().unwrap_or_default()),
        )
        .accept_json()
        .ensure_successful()
        .await?
        .json()?;

    let account = DiscordUser::update_or_create(
        DiscordUser::id.eq(id),
        create!(DiscordUser {
            name: user["username"].as_str().unwrap_or_default(),
            display_name: user["global_name"].as_str(),
            discriminator: user["discriminator"].as_str().unwrap_or("0"),
            avatar: user["avatar"].as_str(),
            ..
        }),
    )
    .await?;
    laravel::db::query!("UPDATE discord_users SET updated_at = now() WHERE id = {id}")
        .update()
        .await?;

    Ok(account)
}

/// Tells Discord to forget a token of ours, so the grant goes away on its side too and not only in our database. Best effort: a failed
/// or impossible revocation (no client credentials configured, Discord unreachable) must not block unlinking or deleting an account.
pub async fn revoke_token(token: &Token) {
    use crate::config::site::Site;
    use laravel::prelude::*;

    let config = laravel::config();
    let site = config.section::<Site>();
    let (Some(client_id), Some(client_secret)) = (&site.discord_client_id, &site.discord_client_secret) else {
        return;
    };
    let (value, hint) = match &token.refresh {
        Some(refresh) => (refresh.as_str(), "refresh_token"),
        None => (token.access.as_str(), "access_token"),
    };

    let result = client::post("https://discord.com/api/oauth2/token/revoke")
        .timeout(5.seconds())
        .form([
            ("client_id", client_id.as_str()),
            ("client_secret", client_secret.as_str()),
            ("token", value),
            ("token_type_hint", hint),
        ])
        .ensure_successful()
        .await;
    if let Err(error) = result {
        tracing::warn!(%error, "Discord did not revoke a token");
    }
}
