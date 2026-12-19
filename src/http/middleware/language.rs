use laravel::auth::Auth;
use laravel::http::{Method, Next, middleware};
use laravel::prelude::*;

use crate::http::handlers::auth::guest_redirect_for_route;
use crate::models::User;
use crate::support::locales;

/// PHP's authentication middleware runs before its language detector. A guest opening an unlocalized authenticated page
/// is therefore sent to the default language's login page (or home page when login is disabled) before the URL would
/// be localized.
#[middleware]
pub async fn redirect_guests_before_language(
    auth: Auth<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let unlocalized_auth_page = matches!(request.path().trim_end_matches('/'), "/settings" | "/profile");

    if request.method() == Method::GET && unlocalized_auth_page && auth.user().await?.is_none() {
        return Ok(guest_redirect_for_route(locales::FALLBACK_ROUTE).into_response());
    }

    Ok(next.run(request).await)
}

/// Guards localized routes: the `{language}` placeholder must not swallow ignored paths such as `/bot-login`.
#[middleware]
pub async fn require_language_in_url(request: Request, next: Next) -> Response {
    if !locales::is_route(locales::first_segment(request.path())) {
        return laravel::abort(404).into_response();
    }

    next.run(request).await
}
