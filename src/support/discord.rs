use laravel::auth::social::{self, Driver, Email, Profile, Tokens};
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
