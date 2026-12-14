use laravel::cache;
use laravel::config::Section;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel_rust_i18n::laravel::translator;
use serde_json::{Value, json};
use std::time::Duration;

use crate::config::analytics::Analytics;
use crate::support::locales;

const CACHE_KEY: &str = "analytics-page-data-v2";

#[derive(db::FromRow)]
struct Daily {
    date: String,
    route_name: Option<String>,
    is_crawler: bool,
    total: i64,
}

#[derive(db::FromRow)]
struct ByRoute {
    route_name: Option<String>,
    is_crawler: bool,
    total: i64,
}

#[derive(db::FromRow)]
struct ByLocale {
    locale: Option<String>,
    is_crawler: bool,
    total: i64,
}

/// The page carries no data, because its HTML is cached for everyone: it loads the numbers from `data`
pub async fn show(config: Section<Analytics>, request: Request) -> laravel::Result<Page> {
    laravel::abort_unless(config.enabled, 404)?;

    let locale = locales::for_request(&request);

    Ok(inertia::render(
        "Analytics/IndexComponent",
        props! { translations => translator().namespaces(locale, &["global", "actions", "botInfo", "analytics", "timestampPicker"]) },
    ))
}

pub async fn data(config: Section<Analytics>) -> laravel::Result<Json<Value>> {
    laravel::abort_unless(config.enabled, 404)?;

    if config.cache_enabled
        && let Some(cached) = cache::get::<Value>(CACHE_KEY).await?
    {
        return Ok(Json(cached));
    }

    let data = collect(config.window_days).await?;
    if config.cache_enabled {
        cache::put(CACHE_KEY, &data, Duration::from_secs(config.cache_ttl_minutes * 60)).await?;
    }

    Ok(Json(data))
}

async fn collect(window_days: i64) -> laravel::Result<Value> {
    let now = laravel::now();
    let since = (now.timestamp() - ((window_days - 1) * 86_400).seconds())
        .in_tz("UTC")?
        .date()
        .to_string();

    let daily = db::query!(
        "SELECT date::text AS date, route_name, is_crawler, SUM(amount)::bigint AS total FROM page_views
         WHERE date >= {since}::date GROUP BY date, route_name, is_crawler ORDER BY date, total DESC"
    )
    .select_as::<Daily>()
    .await?;
    let by_route = db::query!(
        "SELECT route_name, is_crawler, SUM(amount)::bigint AS total FROM page_views
         WHERE date >= {since}::date GROUP BY route_name, is_crawler ORDER BY total DESC"
    )
    .select_as::<ByRoute>()
    .await?;
    let by_locale = db::query!(
        "SELECT locale, is_crawler, SUM(amount)::bigint AS total FROM page_views
         WHERE date >= {since}::date GROUP BY locale, is_crawler ORDER BY total DESC"
    )
    .select_as::<ByLocale>()
    .await?;

    Ok(json!({
        "lastUpdated": now.to_string(),
        "windowDays": window_days,
        "dailyTotals": daily.iter().map(|row| json!({
            "date": row.date, "route": row.route_name, "crawler": row.is_crawler, "total": row.total,
        })).collect::<Vec<_>>(),
        "routeBreakdown": by_route.iter().map(|row| json!({
            "route": row.route_name, "crawler": row.is_crawler, "total": row.total,
        })).collect::<Vec<_>>(),
        "localeBreakdown": by_locale.iter().map(|row| json!({
            "locale": row.locale, "crawler": row.is_crawler, "total": row.total,
        })).collect::<Vec<_>>(),
    }))
}
