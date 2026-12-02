use laravel::cookie::{Cookie, SameSite};
use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::config::site::Site;
use crate::support::local_settings;

/// The settings saved in the visitor's browser
pub async fn show(request: Request) -> Json<local_settings::Settings> {
    Json(local_settings::read(&request))
}

/// Saves settings from the picker, which sends only the ones that changed, in the cookie the server reads the theme from
pub async fn store(request: Request) -> laravel::Result<Response> {
    let changes: Map<String, Value> = request.json()?;
    let saved = local_settings::merge(local_settings::read(&request), changes)?;
    let name = laravel::config().section::<Site>().settings_cookie_name.clone();

    // The picker's own script does not need to read it: the page gets the theme from the server
    let cookie = Cookie::new(name, serde_json::to_string(&saved).map_err(laravel::Error::from)?)
        .same_site(SameSite::Lax)
        .path("/")
        .max_age(365.days());

    Ok(Json(saved).into_response().with_cookie(cookie))
}
