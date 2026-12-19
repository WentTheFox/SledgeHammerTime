use laravel::auth::Auth;
use laravel::model::update;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::models::{CrowdinUser, User};
use crate::support::{crowdin, locales};

/// Unlinks one of the person's Crowdin accounts. As with Discord accounts the row is kept, with its credit overrides, it just no
/// longer belongs to this person.
pub async fn destroy(
    auth: Auth<User>,
    Params(crowdin_user_id): Params<i64>,
    request: Request,
) -> laravel::Result<Redirect> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(401);
    };
    let Some(mut crowdin_user) = user
        .crowdin_users()
        .filter(CrowdinUser::id.eq(crowdin_user_id))
        .first()
        .await?
    else {
        laravel::abort!(404);
    };

    crowdin::clear_stored_tokens(crowdin_user.id).await;
    update!(crowdin_user { user_id: None::<Uuid> }).await?;

    let route = locales::url_segment_for_request(&request);
    Ok(Redirect::to(format!("/{route}/profile")))
}
