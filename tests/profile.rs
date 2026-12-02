use app::models::{DiscordUser, User};
use laravel::auth::social::{self, Provider};
use laravel::testing::prelude::*;
use serde_json::json;

fn discord_login() -> social::SocialFake {
    social::fake().with(
        Provider::new("discord"),
        social::User::fake("111").raw(json!({ "username": "fox", "global_name": "The Fox", "discriminator": "0" })),
    )
}

#[laravel::test]
async fn guests_are_sent_to_log_in(app: Application) {
    app.get("/profile").await.assert_redirect_to("/auth/discord/redirect");
}

#[laravel::test]
async fn the_page_lists_the_connected_discord_accounts(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;

    let page = app
        .get("/profile")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia();

    page.component("Profile/IndexComponent")
        .has_count("discordUsers", 1)
        .equals("discordUsers.0.name", "The Fox");
}

#[laravel::test]
async fn the_name_and_hidden_formats_are_saved(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;

    app.patch("/profile")
        .json(json!({ "name": "Renamed", "hidden_formats": ["R", "t"] }))
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/profile");

    let user = User::query().first().await.unwrap().unwrap();
    assert_eq!(user.name, "Renamed");
    assert_eq!(user.hidden_formats, Some(json!(["R", "t"])));
}

#[laravel::test]
async fn invalid_input_is_rejected(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;

    for body in [
        json!({ "name": "" }),
        json!({ "name": "x".repeat(51) }),
        json!({ "name": "ok", "hidden_formats": ["nope"] }),
    ] {
        app.patch("/profile")
            .json(body)
            .header("accept", "application/json")
            .with_cookies_from(&login)
            .await
            .assert_status(422);
    }
}

#[laravel::test]
async fn deleting_the_account_keeps_the_discord_account(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;

    let deleted = app.delete("/profile").with_cookies_from(&login).await;
    deleted.assert_redirect_to("/");

    assert_eq!(User::query().count().await.unwrap(), 0);
    let discord_user = DiscordUser::query().first().await.unwrap().unwrap();
    assert_eq!(discord_user.user_id, None);

    app.get("/frontend/user-info")
        .with_cookies_from(&deleted)
        .await
        .assert_ok();
}
