use laravel::testing::prelude::*;
use serde_json::json;

/// Every test has a flag file of its own, so that the tests running side by side do not see each other's flag
fn with_flag() -> Application {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let flag = std::env::temp_dir().join(format!(
        "readonly-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));

    app::testing::configure()
        .with_env("APP_READ_ONLY_FLAG", flag.to_string_lossy())
        .create()
}

fn read_only() -> Application {
    app::testing::configure().with_env("APP_READ_ONLY", "true").create()
}

#[laravel::test(app = with_flag)]
async fn pages_are_served_while_the_app_is_read_only(app: Application) {
    app::support::read_only::enable().unwrap();
    let outcome = async {
        app.get("/en/legal").await.assert_ok();
        app.post("/frontend/local-settings")
            .json(json!({ "light-theme": "false" }))
            .await
            .assert_ok();
    }
    .await;
    app::support::read_only::disable().unwrap();

    outcome
}

#[laravel::test(app = read_only)]
async fn writes_are_turned_away_with_a_service_unavailable_answer(app: Application) {
    let response = app.post("/logout").header("accept", "application/json").await;

    response
        .assert_status(503)
        .assert_json_path("message", "This instance is read-only, changes are not accepted.");
    assert!(response.headers().get("retry-after").is_none());
}

#[laravel::test(app = read_only)]
async fn a_visitor_gets_a_page_they_can_wait_on(app: Application) {
    app.delete("/profile")
        .await
        .assert_status(503)
        .assert_see("Maintenance Mode");
    app.get("/bot-login/123/en").await.assert_status(503);
    app.get("/en/legal").await.assert_ok();
}

#[laravel::test(app = with_flag)]
async fn the_deploy_window_asks_clients_to_retry(app: Application) {
    app::support::read_only::enable().unwrap();
    let response = app.post("/logout").header("accept", "application/json").await;
    app::support::read_only::disable().unwrap();

    response.assert_status(503).assert_header("retry-after", "5");
}

#[laravel::test(app = with_flag)]
async fn the_command_flips_the_flag(app: Application) {
    app.command("readonly on").await.assert_successful();
    assert!(app::support::read_only::is_active());
    app.command("readonly off").await.assert_successful();
    assert!(!app::support::read_only::is_active());
    app.command("readonly maybe").await.assert_failed();
}

#[laravel::test(app = read_only)]
async fn the_apis_are_read_only_too(app: Application) {
    app.post("/api/webhook-deliveries")
        .json(json!({}))
        .await
        .assert_status(503);
    app.get("/api/version").await.assert_ok();
}
