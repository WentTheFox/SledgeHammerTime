use app::models::{ApiToken, BOT_ENDPOINTS, DiscordUser, Setting, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

async fn bot_token() -> String {
    let console = User::factory().create().await.unwrap();
    let token = create!(ApiToken {
        user_id: console.id,
        name: "Bot token",
        token_hash: ApiToken::hash("secret"),
        abilities: json!([BOT_ENDPOINTS]),
    })
    .await
    .unwrap();

    format!("Bearer {}|secret", token.id)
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

    let login = app.get(path_of(&login_url)).await;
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
async fn a_changed_bot_link_is_refused(app: Application) {
    let authorization = bot_token().await;

    let login_url = login_url_for(&app, authorization).await;
    let changed = path_of(&login_url).replace("/777/", "/778/");

    app.get(changed).await.assert_status(401);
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
