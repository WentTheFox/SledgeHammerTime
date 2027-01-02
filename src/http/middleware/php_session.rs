use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::User;
use crate::support::php_session;

/// Logs in someone who still carries a session of the PHP app this app replaced, and removes that session from their browser.
/// The PHP app used the `cookie` session driver with the same app key and session cookie name: the session cookie holds the
/// session's ID, and a second cookie named after the ID holds its data.
#[middleware]
pub async fn adopt_php_session(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let Some(id) = request
        .cookie(&laravel::config().session.cookie)
        .filter(|id| php_session::is_session_id(id))
    else {
        return Ok(next.run(request).await);
    };
    let Some(data) = request.cookie(&id) else {
        return Ok(next.run(request).await);
    };

    if !auth.check().await?
        && let Some(user_id) = php_session::user_id(&data, laravel::now().timestamp().as_second())
        && let Some(user) = User::first_where(User::id.eq(user_id)).await?
    {
        auth.login(&user).await?;
    }

    Ok(next.run(request).await.without_cookie(id.as_str()))
}
