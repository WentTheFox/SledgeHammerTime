use laravel::auth::Auth;
use laravel::inertia;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::User;
use crate::support::locales;

pub(crate) const SESSION_KEY: &str = "account_link";
pub(crate) const LOGIN_LOCALE_KEY: &str = "login_locale";

#[laravel::query]
pub struct LinkQuery {
    locale: Option<String>,
}

/// Who asked to link an account of which provider. Without it anyone who could get a person to open a link could have an
/// account attached to whichever session that person's browser happens to hold.
#[derive(Serialize, Deserialize)]
struct Intent {
    provider: String,
    user_id: laravel::str::Uuid,
}

/// Starts linking another account. It is a POST, so that only the site's own pages can send it.
pub async fn store(
    Params(provider): Params<String>,
    Query(query): Query<LinkQuery>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(401);
    };
    if !matches!(provider.as_str(), "discord" | "crowdin" | "github") {
        laravel::abort!(404);
    }

    let locale = query
        .locale
        .as_deref()
        .filter(|locale| locales::is_route(locale))
        .unwrap_or_else(|| locales::url_segment_for_request(&request));
    request.session()?.put(
        SESSION_KEY,
        Intent {
            provider: provider.clone(),
            user_id: user.id,
        },
    );
    request.session()?.put(LOGIN_LOCALE_KEY, locale);

    Ok(inertia::location(format!("/{locale}/oauth/redirect/{provider}"))?.into_response())
}

pub(super) fn was_started(request: &Request, provider: &str, user: &User) -> laravel::Result<bool> {
    let intent = request.session()?.get::<Intent>(SESSION_KEY);

    Ok(intent.is_some_and(|intent| intent.provider == provider && intent.user_id == user.id))
}

/// Like [`was_started`], and uses the intent up
pub(super) fn finish(request: &Request, provider: &str, user: &User) -> laravel::Result<bool> {
    let started = was_started(request, provider, user)?;
    request.session()?.forget(SESSION_KEY);

    Ok(started)
}
