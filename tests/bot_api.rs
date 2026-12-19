use app::models::{
    BOT_ENDPOINTS, BotCommand, BotCommandOption, BotCommandOptionChoice, BotCommandTranslation, DiscordUser, Setting,
};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

async fn bot_token() -> String {
    let console = app::testing::console_user().await;
    let token = app::testing::token_for(&console, "secret", &[BOT_ENDPOINTS]).await;

    format!("Bearer {token}")
}

fn profile() -> serde_json::Value {
    json!({ "name": "fox", "display_name": "The Fox", "discriminator": 0, "avatar": "abc" })
}

async fn login_url_for(app: &Application, authorization: String) -> String {
    app.post("/api/login-link/777/de")
        .header("authorization", authorization)
        .json(profile())
        .await
        .assert_ok()
        .json()["loginUrl"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn path_of(url: &str) -> &str {
    &url[url.find("/bot-login").expect("the link points at the bot login")..]
}

#[laravel::test]
async fn the_bot_reads_settings_over_the_defaults(app: Application) {
    let authorization = bot_token().await;
    let discord_user = DiscordUser::factory().create().await.unwrap();
    create!(Setting {
        setting: "timezone",
        value: json!("GMT+05:30"),
        discord_user_id: discord_user.id
    })
    .await
    .unwrap();

    app.get(format!("/api/settings/{}", discord_user.id))
        .header("authorization", authorization.clone())
        .await
        .assert_ok()
        .assert_json_path("timezone", "GMT+05:30")
        .assert_json_path("ephemeral", true);

    app.get("/api/settings/12345")
        .header("authorization", authorization)
        .await
        .assert_ok()
        .assert_json_path("timezone", "GMT");

    app.get(format!("/api/settings/{}", discord_user.id))
        .await
        .assert_status(401);
}

#[laravel::test]
async fn a_bot_link_logs_the_discord_user_in(app: Application) {
    let authorization = bot_token().await;

    let login_url = login_url_for(&app, authorization).await;

    let login = app.post(path_of(&login_url)).await;
    login.assert_redirect_to("/de/settings");

    let discord_user = DiscordUser::first_where(DiscordUser::id.eq(777_i64))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(discord_user.name, "fox");
    assert!(discord_user.user_id.is_some());

    app.get("/frontend/user-info")
        .with_cookies_from(&login)
        .await
        .assert_ok();
}

#[laravel::test]
async fn opening_a_bot_link_asks_first_and_logs_nobody_in(app: Application) {
    let authorization = bot_token().await;
    let login_url = login_url_for(&app, authorization).await;

    let opened = app.get(path_of(&login_url)).await;
    opened.assert_ok().assert_see("The Fox").assert_see(r#"method="post""#);

    let info = app.get("/frontend/user-info").with_cookies_from(&opened).await;
    assert!(info.json().is_null());
    assert_eq!(DiscordUser::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn a_bot_link_works_once(app: Application) {
    let authorization = bot_token().await;
    let login_url = login_url_for(&app, authorization).await;

    app.post(path_of(&login_url)).await.assert_redirect_to("/de/settings");
    app.post(path_of(&login_url)).await.assert_status(401);
}

#[laravel::test]
async fn an_incomplete_bot_link_fails_validation(app: Application) {
    let browser = app.get("/bot-login/777/en").await;
    browser.assert_redirect();

    app.get("/bot-login/777/en")
        .header("accept", "application/json")
        .await
        .assert_status(422);
    app.post("/bot-login/777/en").await.assert_redirect();
    assert_eq!(DiscordUser::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn a_changed_bot_link_is_refused(app: Application) {
    let authorization = bot_token().await;

    let login_url = login_url_for(&app, authorization).await;
    let changed = path_of(&login_url).replace("/777/", "/778/");

    app.get(changed.clone()).await.assert_status(401);
    app.post(changed).await.assert_status(401);
    assert!(
        DiscordUser::first_where(DiscordUser::id.eq(778_i64))
            .await
            .unwrap()
            .is_none()
    );
}

#[laravel::test]
async fn login_links_need_the_bot_token(app: Application) {
    app.post("/api/login-link/777/de")
        .json(profile())
        .await
        .assert_status(401);
}

fn registered_commands() -> serde_json::Value {
    json!([{
        "id": "1001",
        "name": "at",
        "type": 1,
        "description": "Pick a time",
        "name_localizations": { "de": "um" },
        "options": [{
            "name": "zone",
            "type": 3,
            "required": true,
            "description": "Where",
            "choices": [{ "name": "UTC", "value": "utc", "name_localizations": { "de": "UTC-Zeit" } }]
        }]
    }])
}

async fn put_commands(app: &Application, authorization: &str, body: serde_json::Value, status: u16) {
    app.put("/api/bot-commands")
        .header("authorization", authorization)
        .json(body)
        .await
        .assert_status(status);
}

#[laravel::test]
async fn the_bot_reports_its_commands_and_can_do_it_again(app: Application) {
    let authorization = bot_token().await;

    for _ in 0..2 {
        put_commands(&app, &authorization, registered_commands(), 200).await;
    }

    assert_eq!(BotCommand::query().count().await.unwrap(), 1);
    assert_eq!(BotCommandOption::query().count().await.unwrap(), 1);
    assert_eq!(BotCommandOptionChoice::query().count().await.unwrap(), 1);
    // The command's name, and the choice's name, in German
    assert_eq!(BotCommandTranslation::query().count().await.unwrap(), 2);
}

#[laravel::test]
async fn reported_commands_are_checked(app: Application) {
    let authorization = bot_token().await;
    let invalid = json!([{ "id": "1", "name": "", "type": 9 }]);

    put_commands(&app, &authorization, invalid, 422).await;
    put_commands(&app, &authorization, json!([]), 422).await;
    put_commands(&app, "Bearer 1|wrong", registered_commands(), 401).await;
}

#[laravel::test]
async fn a_token_says_whose_it_is(app: Application) {
    let authorization = bot_token().await;

    app.get("/api/user")
        .header("authorization", authorization)
        .await
        .assert_ok()
        .assert_json_path("name", "Console");
    app.get("/api/user").await.assert_status(401);
}

#[laravel::test]
async fn the_bot_reports_its_time_zones_once(app: Application) {
    let authorization = bot_token().await;

    for _ in 0..2 {
        app.put("/api/bot-timezones")
            .header("authorization", authorization.clone())
            .json(json!({ "timezones": ["Mars/Base", "Europe/Budapest"] }))
            .await
            .assert_status(204);
    }
    assert_eq!(app::models::BotTimezone::query().count().await.unwrap(), 2);

    app.put("/api/bot-timezones")
        .header("authorization", authorization)
        .json(json!({ "timezones": [] }))
        .await
        .assert_status(422);
}

#[laravel::test]
async fn the_credits_of_every_language_are_indexed_for_the_bot(app: Application) {
    use app::models::{CrowdinUser, TranslationCreditOverride, TranslationProgress, Translator};

    let console = app::testing::console_user().await;
    for (id, username, full_name) in [(7, "ada", Some("Ada L")), (8, "REMOVED_USER", None), (9, "bob", None)] {
        create!(CrowdinUser {
            id,
            username,
            full_name,
            avatar_url: None::<&str>,
            user_id: None::<laravel::str::Uuid>
        })
        .await
        .unwrap();
    }
    for user in [7, 8] {
        create!(Translator {
            project_id: 0,
            crowdin_user_id: user,
            language_code: "de",
            translated: 3,
            approved: 0,
            voted: 0
        })
        .await
        .unwrap();
    }
    create!(TranslationProgress {
        project_id: 0,
        language_code: "de",
        translation: 80,
        approval: 40
    })
    .await
    .unwrap();
    create!(TranslationCreditOverride {
        crowdin_user_id: 9,
        language_code: "fr",
        created_by: console.id,
        approved_by: console.id,
        hide: true
    })
    .await
    .unwrap();

    let authorization = bot_token().await;
    let body = app
        .get("/api/crowdin-translator-credits")
        .header("authorization", authorization)
        .await
        .assert_ok()
        .json();

    assert_eq!(
        body["users"]["7"],
        json!({ "username": "ada", "avatarUrl": null, "fullName": "Ada L" })
    );
    assert!(body["users"]["8"].is_null() && body["users"].as_object().unwrap().contains_key("8"));
    assert_eq!(body["languages"]["de"]["translatorIds"], json!(["7", "8"]));
    assert_eq!(
        body["languages"]["de"]["progress"],
        json!({ "approval": 40, "translation": 80 })
    );
    assert_eq!(body["languages"]["fr"]["translatorIds"], json!([]));
    assert!(body["languages"]["fr"]["overrides"]["9"].is_null());
}

#[laravel::test]
async fn the_credits_need_the_bots_token(app: Application) {
    app.get("/api/crowdin-translator-credits").await.assert_status(401);
}

#[laravel::test]
async fn only_the_console_users_tokens_are_bot_tokens(app: Application) {
    let someone = app::models::User::factory().create().await.unwrap();
    let token = app::testing::token_for(&someone, "theirs", &["*"]).await;

    app.get("/api/settings/777")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_status(401);
}

#[laravel::test]
async fn the_api_servers_service_key_is_not_a_bot_token(app: Application) {
    let console = app::testing::console_user().await;
    let token = app::testing::token_for(&console, "service", &["act-as-discord-user"]).await;

    app.get("/api/settings/777")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_status(403)
        .assert_json_path("message", "Invalid ability provided.");
}

#[laravel::test]
async fn any_valid_token_can_ask_who_it_belongs_to(app: Application) {
    let someone = app::models::User::factory().create().await.unwrap();
    let token = app::testing::token_for(&someone, "theirs", &["settings:read"]).await;

    app.get("/api/user")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_ok()
        .assert_json_path("id", someone.id.to_string());
}

#[laravel::test]
async fn an_expired_token_is_no_token(app: Application) {
    let someone = app::models::User::factory().create().await.unwrap();
    let token = app::testing::token_for(&someone, "old", &["*"]).await;
    let mut row = app::models::ApiToken::query().first().await.unwrap().unwrap();
    let expires_at = Some(laravel::now().timestamp() - 60.seconds());
    laravel::model::update!(row { expires_at }).await.unwrap();

    app.get("/api/user")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_status(401);
}
