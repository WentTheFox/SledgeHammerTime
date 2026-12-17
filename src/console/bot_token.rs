use laravel::console::{Console, command};
use laravel::model::create;
use laravel::str::{self, Uuid};

use crate::config::site::Site;
use crate::models::{ApiToken, BOT_ENDPOINTS, USER_TYPE, User};
use crate::support::api_keys::ACT_AS_DISCORD_USER;

pub(super) async fn console_user() -> laravel::Result<User> {
    let configured = laravel::config().section::<Site>().console_user_uuid.clone();
    let Some(id) = configured.and_then(|id| id.parse::<Uuid>().ok()) else {
        return Err(laravel::Error::msg(
            "APP_CONSOLE_USER_UUID has to be set to the UUID of the user the bot's tokens belong to (any new UUID, if there is none yet)",
        ));
    };

    match User::first_where(User::id.eq(id)).await? {
        Some(user) => Ok(user),
        None => Ok(create!(User { id, name: "Console" }).await?),
    }
}

async fn issue(console: &mut Console, name: &str, ability: &str) -> laravel::Result<()> {
    let user = console_user().await?;
    let secret = str::random(40);
    let token = create!(ApiToken {
        tokenable_type: USER_TYPE,
        tokenable_id: user.id,
        name: name,
        token: ApiToken::hash(&secret),
        abilities: Some(ApiToken::encode_abilities(&[ability])),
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
