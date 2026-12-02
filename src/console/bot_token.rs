use laravel::console::{Console, command};
use laravel::model::create;
use laravel::str;

use crate::models::{ApiToken, BOT_ENDPOINTS, User};
use crate::support::api_keys::ACT_AS_DISCORD_USER;

const CONSOLE_USER_NAME: &str = "Console";

pub(super) async fn console_user() -> laravel::Result<User> {
    match User::first_where(User::name.eq(CONSOLE_USER_NAME) & User::email.is_null()).await? {
        Some(user) => Ok(user),
        None => {
            create!(User {
                name: CONSOLE_USER_NAME
            })
            .await
        }
    }
}

async fn issue(console: &mut Console, name: &str, ability: &str) -> laravel::Result<()> {
    let user = console_user().await?;
    let secret = str::random(40);
    let token = create!(ApiToken {
        user_id: user.id,
        name: name,
        token_hash: ApiToken::hash(&secret),
        abilities: serde_json::json!([ability]),
    })
    .await?;

    console.info(format!("Your API token is: {}|{secret}", token.id));

    Ok(())
}

/// Creates a token for the Discord bot, shown once...
#[command("bot-token:generate")]
async fn generate(console: &mut Console) -> laravel::Result<()> {
    issue(console, "Bot token", BOT_ENDPOINTS).await
}

/// Creates the key the API server runs commands with for the bot, shown once...
#[command("bot-token:generate-service-key")]
async fn generate_service_key(console: &mut Console) -> laravel::Result<()> {
    issue(console, "Bot service key", ACT_AS_DISCORD_USER).await
}
