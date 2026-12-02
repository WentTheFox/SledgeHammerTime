use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::inertia::Inertia;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{CrowdinUser, DiscordUser, User};
use crate::support::discord::DISCORD_LINK;

/// The old login address, which sends people on to Discord
pub async fn login() -> Redirect {
    Redirect::to("/auth/discord/redirect")
}

pub async fn redirect(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    social::redirect(provider)
}

pub async fn callback(Params(provider): Params<Provider>, auth: Auth<User>) -> laravel::Result<Redirect> {
    // Crowdin returns here when its redirect URI is the framework's default one, and it only ever links an account
    if provider == Provider::new("crowdin") {
        return callback_authenticated(Params(provider), auth).await;
    }
    if provider != Provider::new("discord") {
        laravel::abort!(404);
    }

    let profile = match social::user(provider).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => return Ok(Redirect::to("/")),
        Err(error) => return Err(error.into()),
    };

    let discord_user = save_discord_user(&profile).await?;

    // Someone who is already logged in is adding another Discord account to theirs
    if let Some(user) = auth.user().await? {
        let mut discord_user = discord_user;
        update!(discord_user { user_id: user.id }).await?;

        return Ok(Redirect::to("/profile"));
    }

    let user = user_for(&discord_user).await?;

    auth.login(&user).remember(true).await?;

    Ok(Redirect::to("/"))
}

/// The return of an already logged-in person who added a Discord or Crowdin account from their profile
pub async fn callback_authenticated(Params(provider): Params<Provider>, auth: Auth<User>) -> laravel::Result<Redirect> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(403);
    };

    if provider == Provider::new("discord") {
        let profile = match social::user(Provider::new(DISCORD_LINK)).await {
            Ok(profile) => profile,
            Err(social::Error::Denied) => return Ok(Redirect::to("/profile")),
            Err(error) => return Err(error.into()),
        };

        let mut discord_user = save_discord_user(&profile).await?;
        update!(discord_user { user_id: user.id }).await?;
    } else if provider == Provider::new("crowdin") {
        let profile = match social::user(provider).await {
            Ok(profile) => profile,
            Err(social::Error::Denied) => return Ok(Redirect::to("/profile")),
            Err(error) => return Err(error.into()),
        };

        save_crowdin_user(&profile, &user).await?;
    } else {
        laravel::abort!(404);
    }

    Ok(Redirect::to("/profile"))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/"))
}

async fn save_discord_user(profile: &social::User) -> laravel::Result<DiscordUser> {
    let id: i64 = profile
        .id
        .parse()
        .map_err(|_| laravel::Error::msg("Discord sent an ID that is not a number"))?;
    let raw = &profile.raw;

    DiscordUser::update_or_create(
        DiscordUser::id.eq(id),
        create!(DiscordUser {
            name: raw["username"].as_str().unwrap_or_default(),
            discriminator: raw["discriminator"].as_str().unwrap_or("0"),
            display_name: raw["global_name"].as_str(),
            avatar: raw["avatar"].as_str(),
            ..
        }),
    )
    .await
}

/// The account a Discord user belongs to, which the first login creates
pub(super) async fn user_for(discord_user: &DiscordUser) -> laravel::Result<User> {
    if let Some(user_id) = discord_user.user_id
        && let Some(user) = User::first_where(User::id.eq(user_id)).await?
    {
        return Ok(user);
    }

    let user = create!(User {
        name: discord_user.public_name()
    })
    .await?;
    let mut discord_user = discord_user.clone();
    update!(discord_user { user_id: user.id }).await?;

    Ok(user)
}

async fn save_crowdin_user(profile: &social::User, user: &User) -> laravel::Result<CrowdinUser> {
    let id: i64 = profile
        .id
        .parse()
        .map_err(|_| laravel::Error::msg("Crowdin sent an ID that is not a number"))?;
    let username = profile.name.as_deref().unwrap_or_default();
    // Crowdin repeats the username as the full name when the person has not set one
    let full_name = profile.nickname.as_deref().filter(|name| *name != username);

    CrowdinUser::update_or_create(
        CrowdinUser::id.eq(id),
        create!(CrowdinUser {
            username,
            full_name,
            avatar_url: profile.avatar.as_deref(),
            user_id: user.id,
            ..
        }),
    )
    .await
}
