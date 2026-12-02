use laravel::console::{Console, command};
use laravel::model::create;
use laravel::str;

use crate::models::{ApiToken, BOT_ENDPOINTS, User};

const CONSOLE_USER_NAME: &str = "Console";

/// Creates a token for the Discord bot, shown once...
#[command("bot-token:generate")]
async fn generate(console: &mut Console) -> laravel::Result<()> {
    let user = match User::first_where(User::name.eq(CONSOLE_USER_NAME) & User::email.is_null()).await? {
        Some(user) => user,
        None => {
            create!(User {
                name: CONSOLE_USER_NAME
            })
            .await?
        }
    };

    let secret = str::random(40);
    let token = create!(ApiToken {
        user_id: user.id,
        name: "Bot token",
        token_hash: ApiToken::hash(&secret),
        abilities: serde_json::json!([BOT_ENDPOINTS]),
    })
    .await?;

    console.info(format!("Your API token is: {}|{secret}", token.id));

    Ok(())
}
