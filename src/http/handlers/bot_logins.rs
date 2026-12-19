use laravel::auth::Auth;
use laravel::axum::http::header;
use laravel::cache;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::Validate;
use laravel_rust_i18n::laravel::translator;
use serde::Deserialize;

use super::auth::user_for;
use super::bot_login_links::LoginLink;
use crate::models::{DiscordUser, User};
use crate::support::locales;

#[derive(Deserialize)]
pub struct LoginParams {
    discord_user_id: i64,
    locale: String,
}

/// The raw query values of a link. They are lenient here so the same validation rules as the bot's creation request
/// can reject a link with a validation redirect instead of a bare query decoding error.
#[laravel::query]
struct LoginProfileQuery {
    name: Option<String>,
    display_name: Option<String>,
    discriminator: Option<String>,
    avatar: Option<String>,
}

struct LoginProfile {
    name: String,
    display_name: Option<String>,
    discriminator: i64,
    avatar: Option<String>,
}

async fn login_profile(request: &Request) -> laravel::Result<LoginProfile> {
    let query = request.query::<LoginProfileQuery>().await?;
    let input = LoginLink {
        name: query.name,
        display_name: query.display_name,
        discriminator: query.discriminator.and_then(|value| value.parse().ok()),
        avatar: query.avatar,
    };
    input.validate().await?;

    Ok(LoginProfile {
        name: input.name.unwrap_or_default(),
        display_name: input.display_name,
        discriminator: input.discriminator.unwrap_or_default(),
        avatar: input.avatar,
    })
}

/// Asks before a bot link logs anyone in: the link works for whoever opens it, and it may have come from someone else
pub async fn show(Params(params): Params<LoginParams>, request: Request) -> laravel::Result<Response> {
    let profile = login_profile(&request).await?;
    laravel::abort_unless(request.has_valid_signature(), 401)?;

    let locale = locales::current_route(&params.locale)
        .or_else(|| locales::is_route(&params.locale).then_some(params.locale.as_str()))
        .and_then(|route| locales::routes().find(|(candidate, _)| *candidate == route))
        .map_or("en", |(_, locale)| locale);
    let t = |key: &str| escape(&translator().trans(locale, &format!("global.botLogin.{key}"), &[]));
    let name = escape(profile.display_name.as_deref().unwrap_or(&profile.name));

    let html = format!(
        r#"<!DOCTYPE html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="robots" content="noindex">
<title>{heading}</title>
<style>
:root {{ color-scheme: light dark; }}
body {{ margin: 0; min-height: 100vh; display: flex; align-items: center; justify-content: center; padding: 16px; font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif; }}
main {{ max-width: 32rem; padding: 1.5rem; border: 1px solid rgba(128,128,128,.3); border-radius: .5rem; }}
.name {{ font-size: 1.25rem; font-weight: 600; overflow-wrap: anywhere; }}
button {{ padding: .5rem 1rem; border: 0; border-radius: .3rem; background: #5865f2; color: #fff; font: inherit; cursor: pointer; }}
</style>
</head>
<body>
<main>
<h1>{heading}</h1>
<p>{account}</p>
<p class="name"><bdi>{name}</bdi></p>
<p>{warning}</p>
<form method="post">
<input type="hidden" name="_token" value="{token}">
<button type="submit">{button}</button>
</form>
</main>
</body>
</html>"#,
        lang = escape(&locale.replace('_', "-")),
        heading = t("heading"),
        account = t("account"),
        warning = t("warning"),
        button = t("continue"),
        token = escape(&request.session()?.token()),
    );

    Ok((
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        html,
    )
        .into_response())
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Logs in the Discord user a bot link was made for, then sends them to their settings. A link does this once.
pub async fn store(
    Params(params): Params<LoginParams>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Redirect> {
    let profile = login_profile(&request).await?;
    laravel::abort_unless(request.has_valid_signature(), 401)?;
    // Kept for longer than a link is valid
    let unused = cache::add(
        &format!("bot-login-used-{}", signature_of(&request)),
        true,
        10.minutes(),
    )
    .await?;
    laravel::abort_unless(unused, 401)?;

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

/// Only called once the signature has been verified, which also means there is exactly one
fn signature_of(request: &Request) -> String {
    request
        .uri()
        .query()
        .unwrap_or_default()
        .split('&')
        .find_map(|pair| pair.strip_prefix("signature="))
        .unwrap_or_default()
        .to_ascii_lowercase()
}
