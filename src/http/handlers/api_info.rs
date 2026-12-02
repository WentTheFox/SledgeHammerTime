use laravel::auth::Auth;
use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel_rust_i18n::laravel::translator;
use serde_json::{Value, json};

use crate::config::site::Site;
use crate::models::{DiscordUser, User};
use crate::support::{api_keys, locales, public_api_spec};

/// Everything about the public API and the MCP server in one place. The page is public, the keys only show for someone who is
/// logged in.
pub async fn show(auth: Auth<User>, site: Section<Site>, request: Request) -> laravel::Result<Page> {
    let user = auth.user().await?;
    let (keys, discord_users) = match &user {
        Some(user) => (
            api_keys::list(user).await?.iter().map(key_for_display).collect(),
            user.discord_users()
                .get()
                .await?
                .iter()
                .map(DiscordUser::for_display)
                .collect(),
        ),
        None => (Vec::new(), Vec::new()),
    };
    let locale = locales::for_request(&request);

    Ok(inertia::render(
        "Api/IndexComponent",
        props! {
            translations => translator().namespaces(locale, &["global", "actions", "api", "profile", "timestampPicker"]),
            openApi => public_api_spec::get().await,
            authenticated => user.is_some(),
            apiUrl => site.public_api_url.trim_end_matches('/').to_owned(),
            apiKeys => keys,
            discordUsers => discord_users,
            apiKeyScopes => api_keys::SCOPES,
            maxApiKeys => api_keys::MAX_KEYS,
        },
    ))
}

fn key_for_display(key: &crate::models::ApiToken) -> Value {
    json!({
        "id": key.id.to_string(),
        "name": key.name,
        "discordUserId": key.discord_user_id.map(|id| id.to_string()),
        "scopes": key.abilities,
        "createdAt": key.created_at,
        "lastUsedAt": key.last_used_at,
        "expiresAt": key.expires_at,
    })
}
