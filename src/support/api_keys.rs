use laravel::model::create;
use laravel::prelude::*;
use laravel::str;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::models::{ApiToken, User};

pub const SCOPES: [&str; 3] = ["timestamps:create", "settings:read", "settings:write"];
pub const EXPIRY_DAYS: [i32; 3] = [30, 90, 365];
pub const MAX_KEYS: u64 = 10;

const SECRET_PREFIX: &str = "htk_";

/// A key's secret is shown once, when it is created or rotated
pub struct NewKey {
    pub token: ApiToken,
    pub plain_text: String,
}

impl NewKey {
    pub fn for_flash(&self) -> Value {
        json!({ "id": self.token.id.to_string(), "name": self.token.name, "token": self.plain_text })
    }
}

pub async fn create_key(
    user: &User,
    discord_user_id: i64,
    name: &str,
    scopes: &[String],
    expires_at: Option<Timestamp>,
) -> laravel::Result<NewKey> {
    let secret = format!("{SECRET_PREFIX}{}", str::random(40));
    let token = create!(ApiToken {
        user_id: user.id,
        name: name,
        token_hash: ApiToken::hash(&secret),
        abilities: json!(scopes),
        discord_user_id: Some(discord_user_id),
        expires_at: expires_at,
    })
    .await?;

    Ok(NewKey {
        plain_text: format!("{}|{secret}", token.id),
        token,
    })
}

/// The keys a person created, newest first
pub async fn list(user: &User) -> laravel::Result<Vec<ApiToken>> {
    ApiToken::query()
        .filter(ApiToken::user_id.eq(user.id) & ApiToken::discord_user_id.is_not_null())
        .order_by(ApiToken::created_at.desc())
        .get()
        .await
}

pub async fn find(user: &User, token_id: i64) -> laravel::Result<Option<ApiToken>> {
    ApiToken::first_where(
        ApiToken::id.eq(token_id) & ApiToken::user_id.eq(user.id) & ApiToken::discord_user_id.is_not_null(),
    )
    .await
}

/// A new key with the name, account and scopes of an old one, which stops working. A key that expires keeps its lifespan.
pub async fn rotate(user: &User, token_id: i64) -> laravel::Result<Option<NewKey>> {
    let Some(old) = find(user, token_id).await? else {
        return Ok(None);
    };
    let Some(discord_user_id) = old.discord_user_id else {
        return Ok(None);
    };
    if !user
        .discord_users()
        .filter(crate::models::DiscordUser::id.eq(discord_user_id))
        .exists()
        .await?
    {
        return Ok(None);
    }

    let scopes: Vec<String> = old
        .abilities
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|scope| scope.as_str())
        .filter(|scope| SCOPES.contains(scope))
        .map(str::to_owned)
        .collect();
    let expires_at = old.expires_at.map(|expires_at| {
        laravel::now().timestamp() + (expires_at.as_second() - old.created_at.as_second()).max(0).seconds()
    });

    let new_key = create_key(user, discord_user_id, &old.name, &scopes, expires_at).await?;
    old.delete().await?;

    Ok(Some(new_key))
}
