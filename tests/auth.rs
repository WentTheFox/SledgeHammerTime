use app::models::{DiscordUser, User};
use laravel::auth::social::{self, Provider};
use laravel::testing::prelude::*;
use serde_json::json;

fn discord_login() -> social::SocialFake {
    social::fake().with(
        Provider::new("discord"),
        social::User::fake("1234567890")
            .raw(json!({ "username": "fox", "global_name": "The Fox", "discriminator": "0", "avatar": null })),
    )
}

#[laravel::test]
async fn logging_in_with_discord_creates_the_account_once(app: Application) {
    let _social = discord_login();

    let first = app.get("/oauth/callback/discord").await;
    first.assert_redirect_to("/");

    let info = app.get("/frontend/user-info").with_cookies_from(&first).await;
    info.assert_ok();
    assert_eq!(info.json()["name"], "The Fox");

    app.get("/oauth/callback/discord").await.assert_redirect_to("/");

    assert_eq!(User::query().count().await.unwrap(), 1);
    assert_eq!(DiscordUser::query().count().await.unwrap(), 1);
}

#[laravel::test]
async fn guests_have_no_user_info(app: Application) {
    let response = app.get("/frontend/user-info").await;

    response.assert_ok();
    assert!(response.json().is_null());
}

#[laravel::test]
async fn logging_out_ends_the_session(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;

    let logout = app.post("/logout").with_cookies_from(&login).await;
    logout.assert_redirect_to("/");

    let info = app.get("/frontend/user-info").with_cookies_from(&logout).await;
    assert!(info.json().is_null());
}

#[laravel::test]
async fn the_frameworks_default_callback_path_logs_in_too(app: Application) {
    let _social = discord_login();

    let login = app.get("/auth/discord/callback").await;
    login.assert_redirect_to("/");

    let info = app.get("/frontend/user-info").with_cookies_from(&login).await;
    assert_eq!(info.json()["name"], "The Fox");
}

#[laravel::test]
async fn a_logged_in_user_adds_another_discord_account(app: Application) {
    let first = social::fake().with(
        Provider::new("discord"),
        social::User::fake("111").raw(json!({ "username": "fox", "discriminator": "0" })),
    );
    let login = app.get("/oauth/callback/discord").await;
    drop(first);

    let _second = social::fake().with(
        Provider::new("discord-auth"),
        social::User::fake("222").raw(json!({ "username": "kit", "discriminator": "0" })),
    );
    app.get("/oauth/callback-auth/discord")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/profile");

    assert_eq!(User::query().count().await.unwrap(), 1);
    let accounts = DiscordUser::query().get().await.unwrap();
    assert_eq!(accounts.len(), 2);
    assert_eq!(accounts[0].user_id, accounts[1].user_id);
}

#[laravel::test]
async fn adding_an_account_needs_a_login(app: Application) {
    let _social = social::fake().with(
        Provider::new("discord-auth"),
        social::User::fake("222").raw(json!({ "username": "kit", "discriminator": "0" })),
    );

    app.get("/oauth/callback-auth/discord").await.assert_status(403);
}

#[laravel::test]
async fn a_logged_in_user_links_a_crowdin_account(app: Application) {
    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);

    let _crowdin = social::fake().with(
        Provider::new("crowdin"),
        social::User::fake("55").name("ada").raw(json!({})),
    );
    app.get("/oauth/callback-auth/crowdin")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/profile");

    let page = app
        .get("/profile")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia();
    page.has_count("crowdinUsers", 1)
        .equals("crowdinUsers.0.username", "ada");
}

#[laravel::test]
async fn crowdin_can_return_to_the_default_callback_path(app: Application) {
    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);

    let _crowdin = social::fake().with(
        Provider::new("crowdin"),
        social::User::fake("55").name("ada").raw(json!({})),
    );
    app.get("/auth/crowdin/callback")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/profile");
    app.get("/auth/github/callback")
        .with_cookies_from(&login)
        .await
        .assert_status(404);
}

#[laravel::test]
async fn unknown_providers_cannot_be_added(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;

    app.get("/oauth/callback-auth/github")
        .with_cookies_from(&login)
        .await
        .assert_status(404);
}
