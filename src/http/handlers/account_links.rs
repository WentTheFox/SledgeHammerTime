use laravel::auth::Auth;
use laravel::inertia;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::User;
use crate::support::discord::DISCORD_LINK;

const SESSION_KEY: &str = "account_link";

/// Who asked to link an account of which provider. Without it anyone who could get a person to open a link could have an
/// account attached to whichever session that person's browser happens to hold.
#[derive(Serialize, Deserialize)]
struct Intent {
    provider: String,
    user_id: laravel::str::Uuid,
}

/// Starts linking another account. It is a POST, so that only the site's own pages can send it.
pub async fn store(Params(provider): Params<String>, auth: Auth<User>, request: Request) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(401);
    };
    let driver = match provider.as_str() {
        "discord" => DISCORD_LINK,
        "crowdin" => "crowdin",
        "github" => "github",
        _ => laravel::abort!(404),
    };

    request.session()?.put(
        SESSION_KEY,
        Intent {
            provider: driver.to_owned(),
            user_id: user.id,
        },
    );

    Ok(inertia::location(format!("/auth/{driver}/redirect"))?.into_response())
}

pub(super) fn was_started(request: &Request, driver: &str, user: &User) -> laravel::Result<bool> {
    let intent = request.session()?.get::<Intent>(SESSION_KEY);

    Ok(intent.is_some_and(|intent| intent.provider == driver && intent.user_id == user.id))
}

/// Like [`was_started`], and uses the intent up
pub(super) fn finish(request: &Request, driver: &str, user: &User) -> laravel::Result<bool> {
    let started = was_started(request, driver, user)?;
    request.session()?.forget(SESSION_KEY);

    Ok(started)
}
