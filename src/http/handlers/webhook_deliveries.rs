use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::models::WebhookDelivery;

#[laravel::input]
#[validate(anyone)]
pub struct Delivery {
    #[validate(min_value(100), max_value(599))]
    status_code: i32,
    #[validate(min_value(0))]
    duration_ms: i32,
    occurred_at: Timestamp,
}

/// The bot reports how Discord's webhook call went, which the bot info page charts
pub async fn store(Valid(delivery): Valid<Delivery>) -> laravel::Result<Json<Value>> {
    let duration = Decimal::from(delivery.duration_ms);

    create!(WebhookDelivery {
        occurred_at: delivery.occurred_at,
        error_count: i32::from(delivery.status_code >= 400),
        avg_duration_ms: duration.clone(),
        p95_duration_ms: duration,
        ..
    })
    .await?;

    Ok(Json(json!({ "success": true })))
}
