use laravel::auth::Auth;
use laravel::inertia;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::{DiscordUser, User};
use crate::support::api_keys::{self, EXPIRY_DAYS, MAX_KEYS, NewKey, SCOPES};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
pub enum Scope {
    #[serde(rename = "timestamps:create")]
    TimestampsCreate,
    #[serde(rename = "settings:read")]
    SettingsRead,
    #[serde(rename = "settings:write")]
    SettingsWrite,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewApiKey {
    #[validate(required, min_length(1), max_length(64))]
    name: String,
    discord_user_id: i64,
    #[validate(min_items(1))]
    scopes: Vec<Scope>,
    expires_in_days: Option<i32>,
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<NewApiKey>) -> laravel::Result<Redirect> {
    let user = signed_in(&auth).await?;
    let mut errors = laravel::validation::InvalidInput::new();

    let owns_account = user
        .discord_users()
        .filter(DiscordUser::id.eq(form.discord_user_id))
        .exists()
        .await?;
    if !owns_account {
        errors.add("discord_user_id", "That Discord account is not linked to you.");
    }
    if form.expires_in_days.is_some_and(|days| !EXPIRY_DAYS.contains(&days)) {
        errors.add("expires_in_days", "Choose one of the offered lifespans.");
    }
    if api_keys::list(&user).await?.len() as u64 >= MAX_KEYS {
        errors.add("name", format!("You can have at most {MAX_KEYS} API keys."));
    }
    if !errors.is_empty() {
        return Err(errors.into());
    }

    let scopes: Vec<String> = form
        .scopes
        .iter()
        .map(|scope| {
            serde_json::to_value(scope)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
        })
        .collect::<Option<_>>()
        .unwrap_or_default();
    debug_assert!(scopes.iter().all(|scope| SCOPES.contains(&scope.as_str())));
    let expires_at = form
        .expires_in_days
        .map(|days| laravel::now().timestamp() + (i64::from(days) * 86_400).seconds());

    let key = api_keys::create_key(&user, form.discord_user_id, &form.name, &unique(scopes), expires_at).await?;

    back_to_the_page(key)
}

pub async fn rotate(auth: Auth<User>, Params(token_id): Params<i64>) -> laravel::Result<Redirect> {
    let user = signed_in(&auth).await?;
    let Some(key) = api_keys::rotate(&user, token_id).await? else {
        laravel::abort!(404)
    };

    back_to_the_page(key)
}

pub async fn destroy(auth: Auth<User>, Params(token_id): Params<i64>) -> laravel::Result<Redirect> {
    let user = signed_in(&auth).await?;
    let Some(key) = api_keys::find(&user, token_id).await? else {
        laravel::abort!(404)
    };
    key.delete().await?;

    Ok(Redirect::back())
}

async fn signed_in(auth: &Auth<User>) -> laravel::Result<User> {
    match auth.user().await? {
        Some(user) => Ok(user),
        None => laravel::abort!(401),
    }
}

/// Flashed rather than a prop, because the key is shown once and must not come back with the browser's back button
fn back_to_the_page(key: NewKey) -> laravel::Result<Redirect> {
    inertia::flash("newApiKey", key.for_flash())?;

    Ok(Redirect::back())
}

fn unique(mut scopes: Vec<String>) -> Vec<String> {
    scopes.sort();
    scopes.dedup();

    scopes
}
