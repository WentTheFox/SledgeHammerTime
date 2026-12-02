use laravel::auth::Auth;
use laravel::model::create;
use laravel::prelude::*;
use serde::Deserialize;

use super::auth::user_for;
use crate::models::{DiscordUser, User};
use crate::support::locales;

#[derive(Deserialize)]
pub struct LoginParams {
    discord_user_id: i64,
    locale: String,
}

/// What the bot knows about the person, signed into the link so it cannot be changed
#[laravel::query]
pub struct LoginProfile {
    name: String,
    display_name: Option<String>,
    discriminator: i64,
    avatar: Option<String>,
}

/// Logs in the Discord user a bot link was made for, then sends them to their settings
pub async fn show(
    Params(params): Params<LoginParams>,
    Query(profile): Query<LoginProfile>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(request.has_valid_signature(), 401)?;

    let discord_user = DiscordUser::update_or_create(
        DiscordUser::id.eq(params.discord_user_id),
        create!(DiscordUser {
            name: profile.name.as_str(),
            discriminator: profile.discriminator.to_string(),
            display_name: profile.display_name.as_deref(),
            avatar: profile.avatar.as_deref(),
            ..
        }),
    )
    .await?;
    let user = user_for(&discord_user).await?;
    auth.login(&user).await?;

    let language = locales::current_route(&params.locale)
        .or_else(|| locales::is_route(&params.locale).then_some(params.locale.as_str()))
        .unwrap_or(locales::FALLBACK_ROUTE);

    Ok(Redirect::to(format!("/{language}/settings")))
}
