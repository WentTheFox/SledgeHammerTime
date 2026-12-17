use laravel::auth::Auth;
use laravel::config::Section;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::config::services::Crowdin;
use crate::models::User;
use crate::support::crowdin;

pub async fn version() -> Json<serde_json::Value> {
    Json(json!({ "laravel": laravel::VERSION }))
}

/// Read twice: the client's clock offset needs both when the request arrived and when the response left
pub async fn ntp() -> Json<serde_json::Value> {
    let request_ts = laravel::now().timestamp().as_millisecond();

    Json(json!({ "requestTs": request_ts, "responseTs": laravel::now().timestamp().as_millisecond() }))
}

/// Who the token belongs to
pub async fn user(auth: Auth<User>) -> laravel::Result<Json<Value>> {
    let Some(user) = auth.user().await? else {
        return Ok(Json(Value::Null));
    };
    // The pages have no use for this one, but it has always been part of the API's answer
    let mut info = user.for_display();
    info["horizonAccess"] = json!(user.horizon_access);

    Ok(Json(info))
}

/// Who translated what in every language, for the bot's credits
pub async fn crowdin_translator_credits() -> laravel::Result<Json<Value>> {
    Ok(Json(crowdin::indexed_report_data().await?))
}

/// Has the translators and the progress of every language fetched from Crowdin again
pub async fn import_crowdin_translators(config: Section<Crowdin>) -> laravel::Result<Json<Value>> {
    let result = crowdin::import(&config).await?;

    Ok(Json(
        json!({ "translators": result.translators, "languages": result.languages }),
    ))
}
