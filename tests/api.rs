use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn the_ntp_endpoint_reports_when_the_request_arrived_and_left(app: Application) {
    app.get("/api/ntp")
        .await
        .assert_ok()
        .assert_json_path_where("requestTs", |ts: i64| ts > 1_700_000_000_000)
        .assert_json_path_where("responseTs", |ts: i64| ts > 1_700_000_000_000);
}

#[laravel::test]
async fn the_api_allows_sixty_requests_a_minute(app: Application) {
    for _ in 0..60 {
        app.get("/api/version").await.assert_ok();
    }

    app.get("/api/version").await.assert_status(429);
}

#[laravel::test]
async fn requests_without_a_token_count_towards_the_limit(app: Application) {
    for _ in 0..60 {
        app.get("/api/user").await.assert_status(401);
    }

    app.get("/api/user").await.assert_status(429);
}
