use laravel::model::create;
use laravel::prelude::*;
use laravel::str;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::models::{ApiToken, DiscordUser, USER_TYPE, User};

pub const SCOPES: [&str; 3] = ["timestamps:create", "settings:read", "settings:write"];
pub const EXPIRY_DAYS: [i32; 3] = [30, 90, 365];
/// How long an expired key is kept after it expired, so it can still be seen and rotated, before it is pruned
pub const EXPIRED_KEY_RETENTION_HOURS: i64 = 24 * 30;

/// A key that lets the API server run commands for the bot, which only the console user can have
pub const ACT_AS_DISCORD_USER: &str = "act-as-discord-user";

const SECRET_PREFIX: &str = "htk_";

/// A key's secret is shown once, when it is created or rotated
pub struct NewKey {
    pub token: ApiToken,
    pub plain_text: String,
}

impl NewKey {
    pub fn reveal(&self) -> Value {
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
        tokenable_type: USER_TYPE,
        tokenable_id: user.id,
        name: name,
        token: ApiToken::hash(&secret),
        abilities: Some(ApiToken::encode_abilities(scopes)),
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
        .filter(
            ApiToken::tokenable_type.eq(USER_TYPE)
                & ApiToken::tokenable_id.eq(user.id)
                & ApiToken::discord_user_id.is_not_null(),
        )
        .order_by(ApiToken::created_at.desc())
        .get()
        .await
}

pub async fn find(user: &User, token_id: i64) -> laravel::Result<Option<ApiToken>> {
    ApiToken::first_where(
        ApiToken::id.eq(token_id)
            & ApiToken::tokenable_type.eq(USER_TYPE)
            & ApiToken::tokenable_id.eq(user.id)
            & ApiToken::discord_user_id.is_not_null(),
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
        .ability_names()
        .into_iter()
        .filter(|scope| SCOPES.contains(&scope.as_str()))
        .collect();
    let expires_at = old.expires_at.map(|expires_at| {
        laravel::now().timestamp() + (expires_at.as_second() - old.created_at.as_second()).max(0).seconds()
    });

    let new_key = create_key(user, discord_user_id, &old.name, &scopes, expires_at).await?;
    old.delete().await?;

    Ok(Some(new_key))
}

/// Deletes the keys that expired more than the given number of hours ago, and returns how many there were
pub async fn prune_expired(hours: i64) -> laravel::Result<u64> {
    let cutoff = laravel::now().timestamp() - (hours * 3600).seconds();

    ApiToken::query()
        .filter(ApiToken::expires_at.is_not_null() & ApiToken::expires_at.lt(cutoff))
        .delete()
        .await
}

/// What the API server needs to know about a key someone presented, or `None` when it is unknown, expired or revoked
pub async fn validate(plain_text: &str) -> laravel::Result<Option<Value>> {
    let Some((id, secret)) = ApiToken::parse(plain_text) else {
        return Ok(None);
    };
    let Some(mut token) = ApiToken::first_where(
        ApiToken::id.eq(id) & ApiToken::token.eq(ApiToken::hash(secret)) & ApiToken::tokenable_type.eq(USER_TYPE),
    )
    .await?
    else {
        return Ok(None);
    };
    if token.is_expired() {
        return Ok(None);
    }
    let Some(owner) = User::first_where(User::id.eq(token.tokenable_id)).await? else {
        return Ok(None);
    };

    // By name only: a wildcard is not a key for the API server, neither as the bot's nor with a person's scopes
    let abilities = token.ability_names();
    let has = |ability: &str| abilities.iter().any(|name| name == ability);
    let key = if has(ACT_AS_DISCORD_USER) {
        if !owner.is_console() {
            return Ok(None);
        }
        // The bot only gets to run commands, never to change settings or manage keys
        json!({ "kind": "service", "discord_user_id": null, "user_id": null, "scopes": [SCOPES[0]], "key_id": token.id.to_string() })
    } else {
        let scopes: Vec<&str> = SCOPES.into_iter().filter(|scope| has(scope)).collect();
        let Some(discord_user_id) = token.discord_user_id.filter(|_| !scopes.is_empty()) else {
            return Ok(None);
        };
        // The account has to still belong to the person who created the key
        let still_theirs =
            DiscordUser::first_where(DiscordUser::id.eq(discord_user_id) & DiscordUser::user_id.eq(owner.id))
                .await?
                .is_some();
        if !still_theirs {
            return Ok(None);
        }
        json!({
            "kind": "user",
            "discord_user_id": discord_user_id.to_string(),
            "user_id": owner.id.to_string(),
            "scopes": scopes,
            "key_id": token.id.to_string(),
        })
    };

    // A write, so not while a deploy window or long read-only period rejects them
    if crate::support::read_only::is_active() {
        return Ok(Some(key));
    }
    let stale = token
        .last_used_at
        .is_none_or(|used| used <= laravel::now().timestamp() - 60.seconds());
    if stale {
        let last_used_at = Some(laravel::now().timestamp());
        laravel::model::update!(token { last_used_at }).await?;
    }

    Ok(Some(key))
}
