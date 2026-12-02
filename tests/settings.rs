use app::models::{DiscordUser, Setting};
use laravel::auth::social::{self, Provider};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn discord_login(id: &str) -> social::SocialFake {
    social::fake().with(
        Provider::new("discord"),
        social::User::fake(id).raw(json!({ "username": "fox", "discriminator": "0" })),
    )
}

async fn settings_of(app: &Application, cookies: &TestResponse) -> Value {
    let page = app
        .get("/settings")
        .with_cookies_from(cookies)
        .await
        .assert_ok()
        .assert_inertia();

    json!({
        "userSettings": page.prop("userSettings").cloned(),
        "defaultSettings": page.prop("defaultSettings").cloned(),
    })
}

#[laravel::test]
async fn guests_are_sent_to_log_in(app: Application) {
    app.get("/settings").await.assert_redirect_to("/oauth/redirect/discord");
}

#[laravel::test]
async fn the_page_lists_the_discord_accounts_of_the_user(app: Application) {
    let _social = discord_login("111");
    let login = app.get("/oauth/callback/discord").await;

    let props = settings_of(&app, &login).await;

    assert_eq!(props["userSettings"].as_array().unwrap().len(), 1);
    assert_eq!(props["userSettings"][0]["user"]["id"], "111");
    assert_eq!(props["defaultSettings"]["timezone"], "GMT");
}

#[laravel::test]
async fn saved_settings_come_back_and_defaults_are_not_stored(app: Application) {
    let _social = discord_login("111");
    let login = app.get("/oauth/callback/discord").await;

    let saved = app
        .put("/settings/111")
        .json(json!({ "timezone": "Europe/Budapest", "format": "default", "ephemeral": false, "defaultAtHour": 9 }))
        .with_cookies_from(&login)
        .await;
    saved.assert_redirect_to("/settings");

    let props = settings_of(&app, &login).await;
    let stored = &props["userSettings"][0]["settings"];

    assert_eq!(stored["timezone"], "Europe/Budapest");
    assert_eq!(stored["ephemeral"], false);
    assert_eq!(stored["defaultAtHour"], 9);
    assert!(
        stored.get("format").is_none(),
        "a value equal to the default is not stored"
    );
    assert_eq!(Setting::query().count().await.unwrap(), 3);
}

#[laravel::test]
async fn saving_again_replaces_what_was_stored(app: Application) {
    let _social = discord_login("111");
    let login = app.get("/oauth/callback/discord").await;

    app.put("/settings/111")
        .json(json!({ "timezone": "Europe/Budapest", "defaultAtHour": 9 }))
        .with_cookies_from(&login)
        .await;
    app.put("/settings/111")
        .json(json!({ "timezone": "UTC+05:30" }))
        .with_cookies_from(&login)
        .await;

    let stored = &settings_of(&app, &login).await["userSettings"][0]["settings"];

    assert_eq!(stored["timezone"], "UTC+05:30");
    assert!(stored.get("defaultAtHour").is_none());
}

#[laravel::test]
async fn invalid_values_are_rejected(app: Application) {
    let _social = discord_login("111");
    let login = app.get("/oauth/callback/discord").await;

    for body in [
        json!({ "timezone": "Nowhere/Land" }),
        json!({ "format": "x" }),
        json!({ "defaultAtHour": 24 }),
    ] {
        let response = app
            .put("/settings/111")
            .json(body)
            .header("accept", "application/json")
            .with_cookies_from(&login)
            .await;

        response.assert_status(422);
    }

    assert_eq!(Setting::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn nobody_edits_the_settings_of_another_account(app: Application) {
    let social = discord_login("111");
    app.get("/oauth/callback/discord").await;
    drop(social);

    let _other = discord_login("222");
    let other_login = app.get("/oauth/callback/discord").await;

    app.put("/settings/111")
        .json(json!({ "ephemeral": false }))
        .with_cookies_from(&other_login)
        .await
        .assert_status(404);

    assert_eq!(DiscordUser::query().count().await.unwrap(), 2);
    assert_eq!(Setting::query().count().await.unwrap(), 0);
}
