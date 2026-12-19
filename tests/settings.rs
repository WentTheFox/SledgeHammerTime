use app::models::{BotCommand, BotCommandOption, BotCommandOptionChoice, BotCommandTranslation, DiscordUser, Setting};
use laravel::auth::social::{self, Provider};
use laravel::model::create;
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
        .get("/en/settings")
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
    app.get("/settings").await.assert_redirect_to("/en/login");
    app.get("/settings")
        .header("accept-language", "hu")
        .await
        .assert_redirect_to("/en/login");
    app.get("/en/settings").await.assert_redirect_to("/en/login");
    app.get("/hu/settings").await.assert_redirect_to("/hu/login");
}

#[laravel::test]
async fn an_unlocalized_settings_page_of_a_signed_in_user_follows_the_browser(app: Application) {
    let _social = discord_login("111");
    let login = app.get("/oauth/callback/discord").await;

    app.get("/settings")
        .with_cookies_from(&login)
        .header("accept-language", "hu")
        .await
        .assert_redirect_to("/hu/settings");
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
    saved.assert_redirect_to("/en/settings");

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

#[laravel::test]
async fn the_choices_are_named_the_way_the_bot_names_them(app: Application) {
    let command = create!(BotCommand {
        id: 42,
        name: "at",
        kind: 1,
        ..
    })
    .await
    .unwrap();
    let option = create!(BotCommandOption {
        bot_command_id: command.id,
        name: "format",
        kind: 3,
        ..
    })
    .await
    .unwrap();
    create!(BotCommandOptionChoice {
        bot_command_option_id: option.id,
        value: json!("f"),
        name: "Short date/time",
        ..
    })
    .await
    .unwrap();
    let translated = create!(BotCommandOptionChoice {
        bot_command_option_id: option.id,
        value: json!("F"),
        name: "Long date/time",
        ..
    })
    .await
    .unwrap();
    create!(BotCommandTranslation {
        command_id: command.id,
        option_id: Some(option.id),
        choice_id: Some(translated.id),
        locale: "hu",
        field: "name",
        value: "Hosszú dátum és idő",
        ..
    })
    .await
    .unwrap();
    let _social = discord_login("111");
    let login = app.get("/oauth/callback/discord").await;

    let choices_in = async |path: &str| {
        let page = app
            .get(path)
            .with_cookies_from(&login)
            .await
            .assert_ok()
            .assert_inertia();
        page.prop("botTranslations").unwrap()["formatOptionChoices"].clone()
    };

    assert_eq!(
        choices_in("/en/settings").await,
        json!({ "f": "Short date/time", "F": "Long date/time" })
    );
    assert_eq!(
        choices_in("/hu/settings").await,
        json!({ "f": "Short date/time", "F": "Hosszú dátum és idő" })
    );
}
