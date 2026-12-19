use laravel::testing::prelude::*;

fn login_disabled() -> Application {
    app::testing::configure()
        .with_env("AUTH_LOGIN_ENABLED", "false")
        .create()
}

#[laravel::test]
async fn the_old_login_addresses_go_on_to_discord(app: Application) {
    app.get("/login").await.assert_redirect_to("/en/login");
    app.get("/en/login")
        .await
        .assert_redirect_to("/en/oauth/redirect/discord");
    app.get("/klingon/login").await.assert_redirect_to("/en/klingon/login");
    app.get("/en/klingon/login").await.assert_not_found();
}

#[laravel::test(app = login_disabled)]
async fn without_logins_every_route_that_starts_or_completes_one_is_missing(app: Application) {
    app.get("/login").await.assert_redirect_to("/en/login");
    for path in [
        "/en/login",
        "/auth/discord/redirect",
        "/oauth/redirect/discord",
        "/oauth/callback/discord",
        "/oauth/callback-auth/discord",
        "/bot-login/1/en",
    ] {
        app.get(path).await.assert_not_found();
    }
    app.get("/settings").await.assert_redirect_to("/en");
    app.get("/en/settings").await.assert_redirect_to("/en");
    app.get("/hu/settings").await.assert_redirect_to("/hu");
    app.get("/profile").await.assert_redirect_to("/en");
    app.get("/en/profile").await.assert_redirect_to("/en");
    app.get("/en/legal").await.assert_ok();
}
