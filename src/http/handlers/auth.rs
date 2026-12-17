use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::inertia::{self, Inertia};
use laravel::model::{create, update};
use laravel::prelude::*;

use super::account_links;
use crate::models::{CrowdinUser, DiscordUser, GithubUser, User};
use crate::support::discord::DISCORD_LINK;
use crate::support::oauth_tokens::StoredToken;

/// Flashed to the profile page when linking an account did not happen, the value says why
const LINK_ERROR: &str = "accountLinkError";
const LINK_EXPIRED: &str = "expired";
const LINK_LINKED_ELSEWHERE: &str = "linkedElsewhere";

/// The old login address, which sends people on to Discord
pub async fn login() -> Redirect {
    Redirect::to("/auth/discord/redirect")
}

pub async fn redirect(
    Params(provider): Params<Provider>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Redirect> {
    for driver in [DISCORD_LINK, "crowdin", "github"] {
        if provider != Provider::new(driver) {
            continue;
        }
        let Some(user) = auth.user().await? else {
            return Ok(Redirect::to("/profile"));
        };
        if !account_links::was_started(&request, driver, &user)? {
            return Ok(Redirect::to("/profile"));
        }
    }

    social::redirect(provider)
}

pub async fn callback(
    Params(provider): Params<Provider>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Redirect> {
    // Crowdin and GitHub return here when their redirect URI is the framework's default one, and they only ever link an account
    if provider == Provider::new("crowdin") || provider == Provider::new("github") {
        return callback_authenticated(Params(provider), auth, request).await;
    }
    if provider != Provider::new("discord") {
        laravel::abort!(404);
    }

    // Always a login, also for someone who is logged in already: linking has a callback of its own
    let profile = match social::user(provider).await {
        Ok(profile) => profile,
        // Denied, not started from this browser, or opened a second time
        Err(social::Error::Denied | social::Error::InvalidState) => return Ok(Redirect::to("/")),
        Err(error) => return Err(error.into()),
    };

    let discord_user = save_discord_user(&profile).await?;
    let user = user_for(&discord_user).await?;

    auth.login(&user).await?;

    Ok(Redirect::to("/"))
}

/// The return of an already logged-in person who added a Discord, Crowdin or GitHub account from their profile
pub async fn callback_authenticated(
    Params(provider): Params<Provider>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Redirect> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(403);
    };

    if provider == Provider::new("discord") {
        if !account_links::finish(&request, DISCORD_LINK, &user)? {
            return link_failed(LINK_EXPIRED);
        }
        match social::user(Provider::new(DISCORD_LINK)).await {
            Ok(profile) => link_discord(&profile, &user).await,
            Err(social::Error::Denied) => Ok(Redirect::to("/profile")),
            Err(social::Error::InvalidState) => link_failed(LINK_EXPIRED),
            Err(error) => Err(error.into()),
        }
    } else if provider == Provider::new("crowdin") {
        if !account_links::finish(&request, "crowdin", &user)? {
            return link_failed(LINK_EXPIRED);
        }
        match social::user(provider).await {
            Ok(profile) => link_crowdin(&profile, &user).await,
            Err(social::Error::Denied) => Ok(Redirect::to("/profile")),
            Err(social::Error::InvalidState) => link_failed(LINK_EXPIRED),
            Err(error) => Err(error.into()),
        }
    } else if provider == Provider::new("github") {
        if !account_links::finish(&request, "github", &user)? {
            return link_failed(LINK_EXPIRED);
        }
        match social::user(provider).await {
            Ok(profile) => link_github(&profile, &user).await,
            Err(social::Error::Denied) => Ok(Redirect::to("/profile")),
            Err(social::Error::InvalidState) => link_failed(LINK_EXPIRED),
            Err(error) => Err(error.into()),
        }
    } else {
        laravel::abort!(404);
    }
}

/// A full page load: an Inertia visit that lands on the same page keeps its components, and with them the user they show.
pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Response> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(inertia.location("/").into_response())
}

async fn link_discord(profile: &social::User, user: &User) -> laravel::Result<Redirect> {
    let id = account_id(profile, "Discord")?;
    if linked_elsewhere(
        DiscordUser::first_where(DiscordUser::id.eq(id))
            .await?
            .and_then(|account| account.user_id),
        user,
    )
    .await?
    {
        return link_failed(LINK_LINKED_ELSEWHERE);
    }

    let mut discord_user = save_discord_user(profile).await?;
    update!(discord_user { user_id: user.id }).await?;

    Ok(Redirect::to("/profile"))
}

async fn link_crowdin(profile: &social::User, user: &User) -> laravel::Result<Redirect> {
    let id = account_id(profile, "Crowdin")?;
    if linked_elsewhere(
        CrowdinUser::first_where(CrowdinUser::id.eq(id))
            .await?
            .and_then(|account| account.user_id),
        user,
    )
    .await?
    {
        return link_failed(LINK_LINKED_ELSEWHERE);
    }

    let account = save_crowdin_user(profile, user).await?;
    crate::support::crowdin::restore_hide_overrides(account.id, user.id).await?;

    Ok(Redirect::to("/profile"))
}

async fn link_github(profile: &social::User, user: &User) -> laravel::Result<Redirect> {
    let id = account_id(profile, "GitHub")?;
    let owner_id = GithubUser::first_where(GithubUser::id.eq(id))
        .await?
        .map(|account| account.user_id);
    if linked_elsewhere(owner_id, user).await? {
        return link_failed(LINK_LINKED_ELSEWHERE);
    }

    let Some(login) = profile.raw["login"].as_str() else {
        return Err(laravel::Error::msg("GitHub sent a profile without a login"));
    };
    GithubUser::update_or_create(
        GithubUser::id.eq(id),
        create!(GithubUser {
            login,
            name: profile.raw["name"].as_str(),
            user_id: user.id,
        }),
    )
    .await?;

    Ok(Redirect::to("/profile"))
}

fn link_failed(reason: &str) -> laravel::Result<Redirect> {
    inertia::flash(LINK_ERROR, reason)?;

    Ok(Redirect::to("/profile"))
}

/// An account that belongs to another HammerTime account stays there, moving it would take it away from that person. An owner
/// that no longer exists (accounts were deleted without a foreign key once) does not count: there is nobody left to take it from.
async fn linked_elsewhere(owner_id: Option<laravel::str::Uuid>, user: &User) -> laravel::Result<bool> {
    match owner_id {
        Some(owner_id) if owner_id != user.id => Ok(User::first_where(User::id.eq(owner_id)).await?.is_some()),
        _ => Ok(false),
    }
}

fn account_id(profile: &social::User, provider: &str) -> laravel::Result<i64> {
    profile
        .id
        .parse()
        .map_err(|_| laravel::Error::msg(format!("{provider} sent an ID that is not a number")))
}

async fn save_discord_user(profile: &social::User) -> laravel::Result<DiscordUser> {
    let id = account_id(profile, "Discord")?;
    let raw = &profile.raw;
    let tokens = StoredToken::from(&profile.token)?;

    DiscordUser::update_or_create(
        DiscordUser::id.eq(id),
        create!(DiscordUser {
            name: raw["username"].as_str().unwrap_or_default(),
            discriminator: raw["discriminator"].as_str().unwrap_or("0"),
            display_name: raw["global_name"].as_str(),
            avatar: raw["avatar"].as_str(),
            access_token: tokens.access,
            refresh_token: tokens.refresh,
            scopes: tokens.scopes,
            token_expires: tokens.expires,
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
    let id = account_id(profile, "Crowdin")?;
    let username = profile.name.as_deref().unwrap_or_default();
    // Crowdin repeats the username as the full name when the person has not set one
    let full_name = profile.nickname.as_deref().filter(|name| *name != username);
    let tokens = StoredToken::from(&profile.token)?;

    CrowdinUser::update_or_create(
        CrowdinUser::id.eq(id),
        create!(CrowdinUser {
            username,
            full_name,
            avatar_url: profile.avatar.as_deref(),
            access_token: tokens.access,
            refresh_token: tokens.refresh,
            scopes: tokens.scopes,
            token_expires: tokens.expires,
            user_id: user.id,
            ..
        }),
    )
    .await
}
