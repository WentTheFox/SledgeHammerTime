use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{ApiToken, BOT_ENDPOINTS, User};

/// Authenticates the Discord bot by its bearer token, which has to be allowed to call the bot's endpoints
#[singleton]
pub struct BotTokens;

impl RequestGuard for BotTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some((id, secret)) = request
            .bearer_token()
            .and_then(ApiToken::parse)
            .map(|(id, secret)| (id, secret.to_owned()))
        else {
            return Ok(None);
        };

        let Some(mut token) =
            ApiToken::first_where(ApiToken::id.eq(id) & ApiToken::token_hash.eq(ApiToken::hash(&secret))).await?
        else {
            return Ok(None);
        };
        if !token.can(BOT_ENDPOINTS) {
            return Ok(None);
        }

        let last_used_at = laravel::now();
        update!(token { last_used_at }).await?;

        User::first_where(User::id.eq(token.user_id)).await
    }
}
