use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::inertia::{self, Inertia};
use laravel::model::{create, update};
use laravel::prelude::*;

use super::account_links::{self, LOGIN_LOCALE_KEY};
use crate::config::site::Site;
use crate::models::{CrowdinUser, DiscordUser, GithubUser, User};
use crate::support::discord::DISCORD_LINK;
use crate::support::locales;
use crate::support::oauth_tokens::StoredToken;

/// The provider in the URL, and the language segment when the route is the localized one
#[derive(serde::Deserialize)]
pub struct AuthRouteParams {
    pub language: Option<String>,
    pub provider: Provider,
}

/// Flashed to the profile page when linking an account did not happen, the value says why
const LINK_ERROR: &str = "accountLinkError";
const LINK_EXPIRED: &str = "expired";
const LINK_LINKED_ELSEWHERE: &str = "linkedElsewhere";

/// Where a guest who opened an authenticated page goes: the login page in the language of that page, or the home page
/// when login is disabled and no login route exists.
pub(crate) fn guest_redirect(request: &Request) -> Redirect {
    guest_redirect_for_route(locales::url_segment_for_request(request))
}

pub(crate) fn guest_redirect_for_route(route: &str) -> Redirect {
    let path = if laravel::config().section::<Site>().login_enabled {
        format!("/{route}/login")
    } else {
        format!("/{route}")
    };

    Redirect::to(path)
}

/// The old login address, which sends people on to Discord in the language they were reading
pub async fn login(request: Request) -> laravel::Result<Redirect> {
    let segment = locales::first_segment(request.path());
    let route = locales::url_segment(segment)
        .or_else(|| locales::url_segment(locales::for_request(&request)))
        .unwrap_or(locales::FALLBACK_ROUTE);
    request.session()?.put(LOGIN_LOCALE_KEY, route);

    Ok(Redirect::to(format!("/{route}/oauth/redirect/discord")))
}

pub async fn redirect(
    Params(route): Params<AuthRouteParams>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Redirect> {
    let provider = route.provider;
    let name = provider.as_str();
    if !matches!(name, "discord" | "crowdin" | "github") {
        laravel::abort!(404);
    }

    let user = auth.user().await?;
    let is_linking = user.is_some() || name != "discord";
    if is_linking {
        let started = match &user {
            Some(user) => account_links::was_started(&request, name, user)?,
            None => false,
        };
        if !started {
            return Ok(profile_redirect(&request, None));
        }
    }

    // Adding a Discord account uses the same Discord application with the callback URI for logged-in people
    let driver = if user.is_some() && name == "discord" {
        DISCORD_LINK
    } else {
        name
    };
    social::redirect(Provider::new(driver.to_owned()))
}

pub async fn callback(
    Params(route): Params<AuthRouteParams>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Redirect> {
    let name = route.provider.as_str().to_owned();

    // GitHub is only ever linked to someone who is logged in already, never a way to log in
    if name == "github" {
        laravel::abort!(404);
    }
    // Crowdin returns to the framework's default callback path as well, and only ever links an account
    if name == "crowdin" && auth.user().await?.is_some() {
        return callback_authenticated(Params(route), auth, request).await;
    }
    if name != "discord" {
        if name == "crowdin" {
            return match social::user(route.provider).await {
                Ok(_) => Err(laravel::Error::msg(
                    "Validated provider crowdin does not match expectations",
                )),
                Err(social::Error::Denied | social::Error::InvalidState) => Ok(home_redirect(&request)),
                Err(error) => Err(error.into()),
            };
        }
        laravel::abort!(404);
    }
    // The login callback is for guests only
    if auth.user().await?.is_some() {
        return Ok(Redirect::to("/"));
    }

    let profile = match social::user(route.provider).await {
        Ok(profile) => profile,
        // Denied, not started from this browser, or opened a second time
        Err(social::Error::Denied | social::Error::InvalidState) => return Ok(home_redirect(&request)),
        Err(error) => return Err(error.into()),
    };

    let discord_user = save_discord_user(&profile).await?;
    let user = user_for(&discord_user).await?;

    auth.login(&user).await?;

    Ok(home_redirect(&request))
}

/// The return of an already logged-in person who added a Discord, Crowdin or GitHub account from their profile
pub async fn callback_authenticated(
    Params(route): Params<AuthRouteParams>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Redirect> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(403);
    };
    let provider = route.provider;
    let name = provider.as_str();
    if !matches!(name, "discord" | "crowdin" | "github") {
        laravel::abort!(404);
    }
    let locale = take_login_route(&request);

    if name == "discord" {
        if !account_links::finish(&request, name, &user)? {
            return link_failed(&request, locale, LINK_EXPIRED);
        }
        match social::user(Provider::new(DISCORD_LINK)).await {
            Ok(profile) => link_discord(&profile, &user, &request, locale).await,
            Err(social::Error::Denied) => Ok(profile_redirect(&request, locale)),
            Err(social::Error::InvalidState) => link_failed(&request, locale, LINK_EXPIRED),
            Err(error) => Err(error.into()),
        }
    } else if name == "crowdin" {
        if !account_links::finish(&request, name, &user)? {
            return link_failed(&request, locale, LINK_EXPIRED);
        }
        match social::user(provider).await {
            Ok(profile) => link_crowdin(&profile, &user, &request, locale).await,
            Err(social::Error::Denied) => Ok(profile_redirect(&request, locale)),
            Err(social::Error::InvalidState) => link_failed(&request, locale, LINK_EXPIRED),
            Err(error) => Err(error.into()),
        }
    } else {
        if !account_links::finish(&request, name, &user)? {
            return link_failed(&request, locale, LINK_EXPIRED);
        }
        match social::user(provider).await {
            Ok(profile) => link_github(&profile, &user, &request, locale).await,
            Err(social::Error::Denied) => Ok(profile_redirect(&request, locale)),
            Err(social::Error::InvalidState) => link_failed(&request, locale, LINK_EXPIRED),
            Err(error) => Err(error.into()),
        }
    }
}

/// A full page load: an Inertia visit that lands on the same page keeps its components, and with them the user they show.
pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Response> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(inertia.location("/").into_response())
}

async fn link_discord(
    profile: &social::User,
    user: &User,
    request: &Request,
    locale: Option<&str>,
) -> laravel::Result<Redirect> {
    let id = account_id(profile, "Discord")?;
    if linked_elsewhere(
        DiscordUser::first_where(DiscordUser::id.eq(id))
            .await?
            .and_then(|account| account.user_id),
        user,
    )
    .await?
    {
        return link_failed(request, locale, LINK_LINKED_ELSEWHERE);
    }

    let mut discord_user = save_discord_user(profile).await?;
    update!(discord_user { user_id: user.id }).await?;

    Ok(profile_redirect(request, locale))
}

async fn link_crowdin(
    profile: &social::User,
    user: &User,
    request: &Request,
    locale: Option<&str>,
) -> laravel::Result<Redirect> {
    let id = account_id(profile, "Crowdin")?;
    if linked_elsewhere(
        CrowdinUser::first_where(CrowdinUser::id.eq(id))
            .await?
            .and_then(|account| account.user_id),
        user,
    )
    .await?
    {
        return link_failed(request, locale, LINK_LINKED_ELSEWHERE);
    }

    let account = save_crowdin_user(profile, user).await?;
    crate::support::crowdin::restore_hide_overrides(account.id, user.id).await?;

    Ok(profile_redirect(request, locale))
}

async fn link_github(
    profile: &social::User,
    user: &User,
    request: &Request,
    locale: Option<&str>,
) -> laravel::Result<Redirect> {
    let id = account_id(profile, "GitHub")?;
    let owner_id = GithubUser::first_where(GithubUser::id.eq(id))
        .await?
        .map(|account| account.user_id);
    if linked_elsewhere(owner_id, user).await? {
        return link_failed(request, locale, LINK_LINKED_ELSEWHERE);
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

    Ok(profile_redirect(request, locale))
}

fn link_failed(request: &Request, locale: Option<&str>, reason: &str) -> laravel::Result<Redirect> {
    inertia::flash(LINK_ERROR, reason)?;

    Ok(profile_redirect(request, locale))
}

/// Where a login returns to: the language the login was started in, or the site root when there was none
fn home_redirect(request: &Request) -> Redirect {
    match take_login_route(request) {
        Some(route) => Redirect::to(format!("/{route}")),
        None => Redirect::to("/"),
    }
}

/// The localized profile page, in the language linking or logging in was started in
fn profile_redirect(request: &Request, locale: Option<&str>) -> Redirect {
    let route = locale
        .and_then(locales::url_segment)
        .unwrap_or_else(|| locales::url_segment_for_request(request));

    Redirect::to(format!("/{route}/profile"))
}

/// Reads the language a login or account link was started in, and uses it up
fn take_login_route(request: &Request) -> Option<&'static str> {
    let locale: String = request.session().ok()?.pull(LOGIN_LOCALE_KEY)?;

    locales::url_segment(&locale)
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
