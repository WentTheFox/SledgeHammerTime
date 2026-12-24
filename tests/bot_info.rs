use app::models::{
    BOT_ENDPOINTS, BotCommand, BotCommandOption, BotCommandOptionChoice, BotCommandTranslation, COMMAND_SOURCE_TYPE,
    OPTION_SOURCE_TYPE, TelemetryUsage, WebhookDelivery,
};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn the_page_lists_commands_with_their_options_choices_and_translations(app: Application) {
    let popular = create!(BotCommand {
        id: 111_111_111_111_111_111,
        name: "at",
        kind: 1,
        total_executions: Some(40),
        ..
    })
    .await
    .unwrap();
    create!(BotCommand {
        id: 2,
        name: "idle",
        kind: 1,
        ..
    })
    .await
    .unwrap();
    let option = create!(BotCommandOption {
        bot_command_id: popular.id,
        name: "format",
        kind: 3,
        order: Some(0),
        ..
    })
    .await
    .unwrap();
    let choice = create!(BotCommandOptionChoice {
        bot_command_option_id: option.id,
        value: json!("d"),
        name: "Short date",
        ..
    })
    .await
    .unwrap();
    create!(BotCommandTranslation {
        command_id: popular.id,
        option_id: Some(option.id),
        choice_id: Some(choice.id),
        locale: "de",
        field: "name",
        value: "Kurzes Datum",
        ..
    })
    .await
    .unwrap();
    create!(BotCommandTranslation {
        command_id: popular.id,
        locale: "fr",
        field: "name",
        value: "à",
        ..
    })
    .await
    .unwrap();

    app.get("/de/app")
        .await
        .assert_ok()
        .assert_inertia()
        .component("BotInfo/IndexComponent")
        .satisfies("translations", |shared: serde_json::Value| {
            shared["botInfo.heading"].is_string()
        })
        .equals("commands.0.id", "111111111111111111")
        .equals("commands.0.options.0.choices.0.name", "Short date")
        .equals("commands.1.name", "idle")
        .equals("commandTranslations.0.value", "Kurzes Datum")
        .equals("webhookDeliveryStatsWindowHours", 12);
}

#[laravel::test]
async fn removed_commands_are_not_listed(app: Application) {
    create!(BotCommand {
        id: 3,
        name: "gone",
        kind: 1,
        deleted_at: Some(laravel::now()),
        ..
    })
    .await
    .unwrap();

    app.get("/en/app")
        .await
        .assert_ok()
        .assert_inertia()
        .component("BotInfo/IndexComponent")
        .missing("commands.0");
}

#[laravel::test]
async fn usage_is_read_per_command_or_option(app: Application) {
    create!(TelemetryUsage {
        source_type: COMMAND_SOURCE_TYPE,
        source_id: "5",
        source: "api",
        date: laravel::time::civil::date(2026, 11, 30),
        value: 7,
        ..
    })
    .await
    .unwrap();
    create!(TelemetryUsage {
        source_type: OPTION_SOURCE_TYPE,
        source_id: "5",
        date: laravel::time::civil::date(2026, 11, 30),
        value: 1,
        ..
    })
    .await
    .unwrap();

    app.get("/frontend/app-usage?id=5&type=command")
        .await
        .assert_ok()
        .assert_json_path("0.value", 7)
        .assert_json_path("0.source", "api")
        .assert_json_path("0.date", "2026-11-30");
    app.get("/frontend/app-usage?id=5&type=other")
        .header("accept", "application/json")
        .await
        .assert_status(422);
    app.get("/frontend/app-usage")
        .header("accept", "application/json")
        .await
        .assert_status(422);
}

async fn bot_token() -> String {
    let console = app::testing::console_user().await;
    let token = app::testing::token_for(&console, "secret", &[BOT_ENDPOINTS]).await;

    format!("Bearer {token}")
}

#[laravel::test]
async fn webhook_deliveries_show_up_in_the_latency_stats(app: Application) {
    let authorization = bot_token().await;
    let now = laravel::now().timestamp().to_string();

    for (status, duration) in [(200, 100), (200, 300), (500, 900)] {
        app.post("/api/webhook-deliveries")
            .header("authorization", authorization.clone())
            .json(json!({ "status_code": status, "duration_ms": duration, "occurred_at": now }))
            .await
            .assert_ok()
            .assert_json_path("success", true);
    }
    assert_eq!(WebhookDelivery::query().count().await.unwrap(), 3);

    let stats = app.get("/frontend/webhook-delivery-stats").await.assert_ok().json();
    let busy: Vec<_> = stats
        .as_array()
        .unwrap()
        .iter()
        .filter(|point| point["requestCount"] != 0)
        .collect();
    assert_eq!(busy.len(), 1);
    assert_eq!(busy[0]["requestCount"], 3);
    assert_eq!(busy[0]["medianDurationMs"], 300.0);
    assert!((busy[0]["errorRate"].as_f64().unwrap() - 0.3333).abs() < 1e-9);
    assert!(stats.as_array().unwrap().len() > 11 * 12);
}

#[laravel::test]
async fn finished_buckets_of_deliveries_are_collapsed_into_one_row(app: Application) {
    for (minutes_ago, errors, duration) in [(60, 0, 100.0), (60, 1, 300.0), (60, 0, 200.0), (0, 0, 50.0)] {
        laravel::db::query!(
            "INSERT INTO webhook_deliveries (id, occurred_at, error_count, avg_duration_ms, p95_duration_ms)
             VALUES (gen_random_uuid(), date_bin('5 minutes', now(), timestamptz '2000-01-01') - make_interval(mins => {minutes_ago}) + interval '1 minute', {errors}, {duration}::float8, {duration}::float8)"
        )
        .insert()
        .await
        .unwrap();
    }

    app.command("webhooks:compress-deliveries").await.assert_successful();

    let mut rows = WebhookDelivery::query().get().await.unwrap();
    rows.sort_by_key(|row| row.request_count);
    assert_eq!(rows.len(), 2);
    assert_eq!(
        (rows[0].request_count, rows[0].avg_duration_ms.to_f64()),
        (1, Some(50.0))
    );
    assert_eq!((rows[1].request_count, rows[1].error_count), (3, 1));
    assert_eq!(
        (rows[1].avg_duration_ms.to_f64(), rows[1].p95_duration_ms.to_f64()),
        (Some(200.0), Some(290.0))
    );
}

#[laravel::test]
async fn deliveries_need_the_bots_token(app: Application) {
    app.post("/api/webhook-deliveries")
        .json(json!({ "status_code": 200, "duration_ms": 1, "occurred_at": laravel::now().timestamp().to_string() }))
        .await
        .assert_status(401);
}

#[laravel::test]
async fn deliveries_are_validated(app: Application) {
    let authorization = bot_token().await;

    app.post("/api/webhook-deliveries")
        .header("authorization", authorization)
        .json(json!({ "status_code": 20, "duration_ms": -1, "occurred_at": "yesterday" }))
        .await
        .assert_status(422);
}

#[laravel::test]
async fn the_sitemap_lists_every_language(app: Application) {
    let response = app.get("/sitemap.xml").await;
    let response = response.assert_ok().assert_header("content-type", "application/xml");
    let xml = response.text();

    assert!(xml.starts_with("<?xml"));
    assert!(xml.contains("/zh-TW/app</loc>"));
    assert!(xml.contains("/mn/legal</loc>"));
    assert!(!xml.contains("/cy/legal</loc>"));
    assert!(!xml.contains("/fi/legal</loc>"));
    assert!(xml.contains("/en/legal</loc>"));
    assert!(xml.contains("/en/api</loc>"));
    assert!(xml.contains("/en/analytics</loc>"));
}

#[laravel::test]
async fn the_clock_can_be_synced_through_the_frontend(app: Application) {
    let body = app.get("/frontend/ntp").await.assert_ok().json();

    assert!(body["responseTs"].as_i64().unwrap() >= body["requestTs"].as_i64().unwrap());
}
