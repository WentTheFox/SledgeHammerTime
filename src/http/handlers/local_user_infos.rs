use laravel::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::models::{CrowdinUser, DiscordUser, User};

#[derive(Deserialize)]
pub struct LocalUserInfoParams {
    provider: String,
    id: i64,
}

/// An account linked to the logged-in person, as the profile shows it
pub async fn show(Params(params): Params<LocalUserInfoParams>, request: Request) -> laravel::Result<Response> {
    let Some(user) = request.user::<User>().await? else {
        return Ok(error(401, "You must be logged in to use this endpoint"));
    };

    let account = match params.provider.as_str() {
        "discord" => DiscordUser::first_where(DiscordUser::id.eq(params.id))
            .await?
            .map(|account| (account.user_id, account.for_display())),
        "crowdin" => CrowdinUser::first_where(CrowdinUser::id.eq(params.id))
            .await?
            .map(|account| (account.user_id, account.for_display())),
        provider => return Ok(error(404, &format!("Unsupported provider {provider}"))),
    };

    Ok(match account {
        None => error(404, "Requested user is not found in local database"),
        Some((owner, _)) if owner != Some(user.id) => error(403, "Requested user is not linked to your account"),
        Some((_, info)) => Json(info).into_response(),
    })
}

fn error(status: u16, message: &str) -> Response {
    (
        StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_REQUEST),
        Json::<Value>(json!({ "error": message })),
    )
        .into_response()
}
