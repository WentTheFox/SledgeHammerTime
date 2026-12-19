use laravel::auth::Auth;
use laravel::prelude::*;

use crate::models::{GithubUser, User};
use crate::support::locales;

pub async fn destroy(
    auth: Auth<User>,
    Params(github_user_id): Params<i64>,
    request: Request,
) -> laravel::Result<Redirect> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(401);
    };

    let owned = GithubUser::id.eq(github_user_id) & GithubUser::user_id.eq(user.id);
    if GithubUser::first_where(owned.clone()).await?.is_none() {
        laravel::abort!(404);
    }
    GithubUser::query().filter(owned).delete().await?;

    let route = locales::url_segment_for_request(&request);
    Ok(Redirect::to(format!("/{route}/profile")))
}
