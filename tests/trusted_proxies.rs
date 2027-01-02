use laravel::prelude::*;
use laravel::testing::prelude::*;

fn app_behind_a_proxy() -> Application {
    app::testing::configure().with_env("TRUSTED_PROXIES", " *, ").create()
}

#[laravel::test(app = app_behind_a_proxy)]
async fn the_app_starts_with_a_list_of_trusted_proxies(app: Application) {
    app.get("/up").await.assert_ok();
}
