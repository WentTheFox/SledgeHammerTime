use crate::models::{CrowdinUser, DiscordUser, User};
use laravel_rust_i18n::laravel::__;

/// An avatar a translator picks is stored as `provider://<provider>/<id>`, so the picture follows the account behind it
pub fn parse_uri(uri: &str) -> Option<(&str, &str)> {
    let (provider, id) = uri.strip_prefix("provider://")?.split_once('/')?;
    let id = id.trim_start_matches('/');

    (matches!(provider, "discord" | "gravatar" | "libravatar" | "crowdin") && !id.is_empty()).then_some((provider, id))
}

pub fn build_uri(provider: &str, id: &str) -> String {
    format!("provider://{provider}/{id}")
}

/// The address of the picture, or why the picker's choice is not acceptable for this person
pub async fn validate(user: &User, uri: &str) -> laravel::Result<Result<String, String>> {
    let Some((provider, id)) = parse_uri(uri) else {
        return Ok(Err(__("validation.custom.avatar_invalid_uri", &[])));
    };

    Ok(match provider {
        "discord" | "crowdin" => {
            let Ok(numeric_id) = id.parse::<i64>() else {
                return Ok(Err(__(
                    "validation.custom.avatar_id_not_numeric",
                    &[("provider", provider)],
                )));
            };

            let url = if provider == "discord" {
                DiscordUser::first_where(DiscordUser::id.eq(numeric_id) & DiscordUser::user_id.eq(user.id))
                    .await?
                    .map(|discord_user| discord_user.avatar_url())
            } else {
                CrowdinUser::first_where(CrowdinUser::id.eq(numeric_id) & CrowdinUser::user_id.eq(user.id))
                    .await?
                    .and_then(|crowdin_user| crowdin_user.avatar_url)
            };

            url.ok_or_else(|| __("validation.custom.avatar_not_connected", &[("provider", provider)]))
        }
        _ => hash_url(provider, id),
    })
}

/// The picture behind a stored URI, for showing it in the credits
pub async fn resolve_uri(uri: &str) -> laravel::Result<Option<String>> {
    let Some((provider, id)) = parse_uri(uri) else {
        return Ok(None);
    };

    Ok(match provider {
        "discord" => match id.parse::<i64>() {
            Ok(id) => DiscordUser::first_where(DiscordUser::id.eq(id))
                .await?
                .map(|user| user.avatar_url()),
            Err(_) => None,
        },
        "crowdin" => match id.parse::<i64>() {
            Ok(id) => CrowdinUser::first_where(CrowdinUser::id.eq(id))
                .await?
                .and_then(|user| user.avatar_url),
            Err(_) => None,
        },
        _ => hash_url(provider, id).ok(),
    })
}

fn hash_url(provider: &str, hash: &str) -> Result<String, String> {
    if hash.len() != 32 || !hash.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(__("validation.custom.avatar_invalid_hash", &[("provider", provider)]));
    }

    Ok(match provider {
        "libravatar" => format!("https://seccdn.libravatar.org/avatar/{hash}?s=128"),
        _ => format!("https://www.gravatar.com/avatar/{hash}?size=128&rating=g"),
    })
}
