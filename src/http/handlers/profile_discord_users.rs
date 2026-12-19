use laravel::auth::Auth;
use laravel::model::update;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::models::{DiscordUser, User};
use crate::support::{discord, locales};

/// Unlinks one of the person's Discord accounts. The account and its bot settings are kept, it just no longer belongs to this
/// person, so it can be linked to another HammerTime account. The last one cannot go: it is what they log in with, and the next
/// Discord login would create a brand new HammerTime account instead of returning to this one.
pub async fn destroy(
    auth: Auth<User>,
    Params(discord_user_id): Params<i64>,
    request: Request,
) -> laravel::Result<Redirect> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(401);
    };
    let Some(mut discord_user) = user
        .discord_users()
        .filter(DiscordUser::id.eq(discord_user_id))
        .first()
        .await?
    else {
        laravel::abort!(404);
    };
    if user.discord_users().count().await? <= 1 {
        laravel::abort!(403);
    }

    discord::revoke_stored_tokens(discord_user.id).await;
    update!(discord_user { user_id: None::<Uuid> }).await?;

    let route = locales::url_segment_for_request(&request);
    Ok(Redirect::to(format!("/{route}/profile")))
}
