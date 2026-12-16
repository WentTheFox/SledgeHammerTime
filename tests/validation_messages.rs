//! Forms post to URLs without a language in them. They send the language of their page as `Accept-Language`
//! (`resources/js/utils/page-language.ts`), which is what their validation messages are in.
use laravel::auth::social::{self, Provider};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

fn discord_login() -> social::SocialFake {
    social::fake().with(
        Provider::new("discord"),
        social::User::fake("111").raw(json!({ "username": "fox", "global_name": "The Fox", "discriminator": "0" })),
    )
}

async fn log_in(app: &Application) -> TestResponse {
    app.get("/oauth/callback/discord").await
}

#[laravel::test]
async fn a_rule_is_explained_in_the_language_of_the_page(app: Application) {
    let _social = discord_login();
    let login = log_in(&app).await;

    app.patch("/profile")
        .header("accept-language", "de")
        .json(json!({ "name": "" }))
        .with_cookies_from(&login)
        .await
        .assert_status(422)
        .assert_see("Name muss ausgefüllt werden.");
}

#[laravel::test]
async fn pages_opened_in_other_languages_change_nothing(app: Application) {
    let _social = discord_login();
    let login = log_in(&app).await;
    app.get("/hu/profile").with_cookies_from(&login).await.assert_ok();

    app.patch("/profile")
        .header("accept-language", "de")
        .json(json!({ "name": "" }))
        .with_cookies_from(&login)
        .await
        .assert_status(422)
        .assert_see("Name muss ausgefüllt werden.");
}

#[laravel::test]
async fn the_values_of_a_rule_are_filled_in(app: Application) {
    let _social = discord_login();
    let login = log_in(&app).await;

    app.patch("/profile")
        .header("accept-language", "de")
        .json(json!({ "name": "x".repeat(51) }))
        .with_cookies_from(&login)
        .await
        .assert_status(422)
        .assert_see("Name darf maximal 50 Zeichen haben.");
}

#[laravel::test]
async fn the_apps_own_messages_are_translated(app: Application) {
    let _social = discord_login();
    let login = log_in(&app).await;

    app.post("/api-keys")
        .header("accept-language", "hu")
        .json(json!({ "name": "CI", "discord_user_id": 222, "scopes": ["settings:read"] }))
        .with_cookies_from(&login)
        .await
        .assert_status(422)
        .assert_see("Ez a Discord-fiók nincs a fiókodhoz kapcsolva.");
}

#[laravel::test]
async fn a_plural_is_counted(app: Application) {
    let _social = discord_login();
    let login = log_in(&app).await;

    app.post("/api-keys")
        .header("accept-language", "en")
        .json(json!({ "name": "CI", "discord_user_id": 111, "scopes": [] }))
        .with_cookies_from(&login)
        .await
        .assert_status(422)
        .assert_see("The scopes field must have at least 1 item.");
}

#[laravel::test]
async fn the_form_shows_the_translated_message_after_the_redirect(app: Application) {
    let _social = discord_login();
    let login = log_in(&app).await;

    app.patch("/profile")
        .header("accept", "text/html, application/xhtml+xml")
        .header("accept-language", "de")
        .header("x-inertia", "true")
        .header("referer", "http://localhost/de/profile")
        .form(json!({ "name": "" }))
        .with_cookies_from(&login)
        .await
        .assert_redirect();

    app.get("/de/profile")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("errors.name", "Name muss ausgefüllt werden.");
}
