use std::collections::BTreeMap;

use laravel::cache;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::models::WebhookDelivery;

pub const WINDOW_HOURS: i64 = 12;
const BUCKET_SECONDS: i64 = 5 * 60;
const CACHE_KEY: &str = "webhook-delivery-stats-v1";

/// Five-minute slots of the last hours, for the latency chart. Slots without a request are listed too, so the chart's time
/// axis stays evenly spaced.
pub async fn show() -> laravel::Result<Json<Value>> {
    if let Some(cached) = cache::get::<Value>(CACHE_KEY).await? {
        return Ok(Json(cached));
    }

    let stats = collect().await?;
    cache::put(CACHE_KEY, &stats, std::time::Duration::from_secs(30)).await?;

    Ok(Json(stats))
}

#[derive(Default)]
struct Bucket {
    requests: i64,
    errors: i64,
    weighted_average: f64,
    averages: Vec<f64>,
    p95s: Vec<f64>,
}

async fn collect() -> laravel::Result<Value> {
    let now = laravel::now().timestamp().as_second();
    let window_start = (now - (WINDOW_HOURS - 1) * 3600).div_euclid(3600) * 3600;

    let since = Timestamp::from_second(window_start).map_err(|error| laravel::Error::msg(error.to_string()))?;
    let mut buckets: BTreeMap<i64, Bucket> = BTreeMap::new();
    for delivery in WebhookDelivery::query()
        .filter(WebhookDelivery::occurred_at.ge(since))
        .get()
        .await?
    {
        let slot = delivery.occurred_at.as_second().div_euclid(BUCKET_SECONDS) * BUCKET_SECONDS;
        let bucket = buckets.entry(slot).or_default();
        bucket.requests += i64::from(delivery.request_count);
        bucket.errors += i64::from(delivery.error_count);
        let average = delivery.avg_duration_ms.to_f64().unwrap_or_default();
        bucket.weighted_average += average * f64::from(delivery.request_count);
        bucket.averages.push(average);
        bucket.p95s.push(delivery.p95_duration_ms.to_f64().unwrap_or_default());
    }

    let last_slot = now.div_euclid(BUCKET_SECONDS) * BUCKET_SECONDS;
    let slots = (window_start..=last_slot).step_by(BUCKET_SECONDS as usize);

    Ok(Value::Array(
        slots
            .map(|slot| {
                let label = Timestamp::from_second(slot)
                    .map(|at| at.to_string())
                    .unwrap_or_default();
                match buckets.get_mut(&slot) {
                    Some(bucket) if bucket.requests > 0 => json!({
                        "bucket": label,
                        "requestCount": bucket.requests,
                        "errorRate": round(bucket.errors as f64 / bucket.requests as f64, 4),
                        "avgDurationMs": round(bucket.weighted_average / bucket.requests as f64, 1),
                        "medianDurationMs": round(percentile(&mut bucket.averages, 0.5), 1),
                        "p95DurationMs": round(percentile(&mut bucket.p95s, 0.95), 1),
                    }),
                    _ => json!({
                        "bucket": label,
                        "requestCount": 0,
                        "errorRate": 0,
                        "avgDurationMs": null,
                        "medianDurationMs": null,
                        "p95DurationMs": null,
                    }),
                }
            })
            .collect(),
    ))
}

/// Continuous percentile, interpolating between the two nearest values like Postgres' `percentile_cont`
fn percentile(values: &mut [f64], fraction: f64) -> f64 {
    values.sort_by(f64::total_cmp);
    let position = fraction * (values.len() - 1) as f64;
    let (below, above) = (position.floor() as usize, position.ceil() as usize);

    values[below] + (values[above] - values[below]) * (position - below as f64)
}

fn round(value: f64, places: i32) -> f64 {
    let factor = 10f64.powi(places);

    (value * factor).round() / factor
}
