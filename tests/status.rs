use laravel::testing::prelude::*;

fn app_on_a_build() -> Application {
    app::testing::configure()
        .with_env("GIT_COMMIT_HASH", "abc1234def5678")
        .create()
}

#[laravel::test(app = app_on_a_build)]
async fn the_status_reports_the_running_build_and_its_dependencies(app: Application) {
    app.get("/status").await.assert_ok().assert_json(json!({
        "status": "ok",
        "build": "abc1234",
        "checks": { "database": true, "cache": true },
    }));
}
