use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::models::{ApiToken, BOT_ENDPOINTS, USER_TYPE, User};

/// Authenticates a program by any bearer token of ours that has not expired
#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
        Ok(authenticate(request).await?.map(|(_, user)| user))
    }
}

/// Authenticates the Discord bot: the token has to belong to the console user and be allowed to call the bot's endpoints. Other
/// people's keys are not, and neither is the service key of the API server.
#[singleton]
pub struct BotTokens;

impl RequestGuard for BotTokens {
    type User = User;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
        let Some((token, user)) = authenticate(request).await? else {
            return Ok(None);
        };
        if !user.is_console() {
            return Err(laravel::abort_with(
                StatusCode::UNAUTHORIZED,
                "This token is not allowed to do that.",
            ));
        }
        if !token.can(BOT_ENDPOINTS) {
            return Err(laravel::abort_with(StatusCode::FORBIDDEN, "Invalid ability provided."));
        }

        Ok(Some(user))
    }
}

async fn authenticate(request: &Request) -> laravel::Result<Option<(ApiToken, User)>> {
    let Some((id, secret)) = request
        .bearer_token()
        .and_then(ApiToken::parse)
        .map(|(id, secret)| (id, secret.to_owned()))
    else {
        return Ok(None);
    };

    let Some(token) = ApiToken::first_where(
        ApiToken::id.eq(id) & ApiToken::token.eq(ApiToken::hash(&secret)) & ApiToken::tokenable_type.eq(USER_TYPE),
    )
    .await?
    else {
        return Ok(None);
    };
    if token.is_expired() {
        return Ok(None);
    }
    let Some(user) = User::first_where(User::id.eq(token.tokenable_id)).await? else {
        return Ok(None);
    };

    Ok(Some((token, user)))
}
