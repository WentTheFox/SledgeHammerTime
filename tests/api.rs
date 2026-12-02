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
