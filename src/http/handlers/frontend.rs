use laravel::prelude::*;
use serde_json::Value;

use crate::models::User;

/// The logged-in person for the pages the cache serves to everyone, so those pages can fill in the user menu themselves
pub async fn user_info(request: Request) -> laravel::Result<Json<Value>> {
    let user: Option<User> = request.user().await?;

    Ok(Json(user.map_or(Value::Null, |user| user.for_display())))
}
