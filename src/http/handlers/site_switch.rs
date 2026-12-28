use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, KeyInit, Mac};
use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::str;
use serde_json::{Value, json};
use sha2::Sha256;

use crate::config::site::Site;
use crate::models::User;

/// Long enough to post a form, too short for a ticket found later to be of any use
const LIFETIME_SECONDS: i64 = 60;

#[laravel::input]
#[validate(authenticated)]
pub struct SwitchSite {
    /// The page the visitor is on, which they arrive at on the other site
    #[validate(required, max_length(2048))]
    path: Option<String>,
}

/// A signed ticket that the other site accepts once, to sign in the person who is signed in here. The browser posts it there,
/// which keeps it out of addresses and access logs.
pub async fn store(auth: Auth<User>, Valid(form): Valid<SwitchSite>) -> laravel::Result<Response> {
    let config = laravel::config();
    let site = config.section::<Site>();
    let Some(secret) = site.site_switch_secret.as_deref().filter(|secret| !secret.is_empty()) else {
        laravel::abort!(404)
    };
    let Some(user) = auth.user().await? else {
        laravel::abort!(401)
    };

    let claims = json!({
        "sub": user.id.to_string(),
        "exp": laravel::now().timestamp().as_second() + LIFETIME_SECONDS,
        "jti": str::uuid().to_string(),
        "path": form.path.unwrap_or_default(),
    });

    Ok(Json(json!({
        "url": format!("{}/site-switch", site.site_switch_url.trim_end_matches('/')),
        "ticket": sign(&claims, secret)?,
    }))
    .into_response())
}

/// The claims in URL-safe base64, a dot, and the HMAC-SHA256 of that text in hex
fn sign(claims: &Value, secret: &str) -> laravel::Result<String> {
    let payload = URL_SAFE_NO_PAD.encode(claims.to_string());
    let mut mac =
        Hmac::<Sha256>::new_from_slice(secret.as_bytes()).map_err(|error| laravel::Error::msg(error.to_string()))?;
    mac.update(payload.as_bytes());

    Ok(format!("{payload}.{}", hex::encode(mac.finalize().into_bytes())))
}
