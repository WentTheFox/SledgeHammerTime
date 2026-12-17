use laravel::prelude::*;
use laravel::url;
use serde::Deserialize;
use serde_json::{Value, json};

use super::bot_logins;

#[derive(Deserialize)]
pub struct LoginLinkParams {
    discord_user_id: i64,
    locale: String,
}

/// Who the link is for, as the bot knows them
#[laravel::input]
#[validate(anyone)]
pub struct LoginLink {
    #[validate(required, max_length(32))]
    pub name: Option<String>,
    #[validate(max_length(32))]
    pub display_name: Option<String>,
    #[validate(required, min_value(0), max_value(9999))]
    pub discriminator: Option<i64>,
    #[validate(max_length(64))]
    pub avatar: Option<String>,
}

/// A link that logs a Discord user into the website, which the bot sends them
pub async fn store(
    Params(params): Params<LoginLinkParams>,
    Valid(form): Valid<LoginLink>,
) -> laravel::Result<Json<Value>> {
    let mut pairs = vec![
        ("discord_user_id", params.discord_user_id.to_string()),
        ("locale", params.locale),
        ("name", form.name.unwrap_or_default()),
        ("discriminator", form.discriminator.unwrap_or_default().to_string()),
    ];
    pairs.extend(form.display_name.map(|name| ("display_name", name)));
    pairs.extend(form.avatar.map(|avatar| ("avatar", avatar)));

    let expires_at = laravel::now() + 5.minutes();
    let expires_unix = expires_at.timestamp().as_second();
    let login_url = url::temporary_signed_route(bot_logins::show, expires_at, pairs)?;

    Ok(Json(json!({ "loginUrl": login_url, "expiresAt": expires_unix })))
}
