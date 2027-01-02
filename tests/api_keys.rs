use app::models::ApiToken;
use laravel::auth::social::{self, Provider};
use laravel::testing::prelude::*;
use serde_json::json;

fn discord_login() -> social::SocialFake {
    social::fake().with(
        Provider::new("discord"),
        social::User::fake("111").raw(json!({ "username": "fox", "global_name": "The Fox", "discriminator": "0" })),
    )
}

fn new_key() -> serde_json::Value {
    json!({ "name": "CI", "discord_user_id": 111, "scopes": ["timestamps:create", "settings:read"], "expires_in_days": 30 })
}

#[laravel::test]
async fn the_api_page_is_public_and_lists_no_keys_to_guests(app: Application) {
    app.get("/de/api")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Api/IndexComponent")
        .equals("authenticated", false)
        .satisfies("translations", |shared: serde_json::Value| {
            shared["api.heading"].is_string()
        })
        .has_count("apiKeys", 0);
}

#[laravel::test]
async fn a_key_is_created_for_a_linked_account_and_shown_once(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;

    app.post("/api-keys")
        .json(new_key())
        .with_cookies_from(&login)
        .await
        .assert_ok();

    let token = ApiToken::query().first().await.unwrap().unwrap();
    assert_eq!(token.discord_user_id, Some(111));
    assert!(token.expires_at.is_some());
    assert!(token.can("settings:read"));
    assert!(!token.can("settings:write"));

    app.get("/en/api")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("authenticated", true)
        .equals("apiKeys.0.name", "CI")
        .equals("apiKeys.0.scopes", json!(["settings:read", "timestamps:create"]))
        .equals("discordUsers.0.id", "111");
}

#[laravel::test]
async fn a_new_key_is_only_in_the_response_that_created_it(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;

    app.post("/api-keys")
        .json(new_key())
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_see("htk_");

    app.get("/en/api")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_dont_see("htk_")
        .assert_dont_see("newApiKey");
}

#[laravel::test]
async fn keys_cannot_act_as_accounts_of_other_people(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;

    let mut body = new_key();
    body["discord_user_id"] = json!(222);
    app.post("/api-keys")
        .json(body)
        .with_cookies_from(&login)
        .await
        .assert_status(422);
    for invalid in [
        json!({ "name": "", "discord_user_id": 111, "scopes": ["settings:read"] }),
        json!({ "name": "CI", "discord_user_id": 111, "scopes": [] }),
        json!({ "name": "CI", "discord_user_id": 111, "scopes": ["admin"] }),
        json!({ "name": "CI", "discord_user_id": 111, "scopes": ["settings:read"], "expires_in_days": 7 }),
    ] {
        app.post("/api-keys")
            .json(invalid)
            .with_cookies_from(&login)
            .await
            .assert_status(422);
    }
    assert_eq!(ApiToken::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn guests_cannot_create_keys(app: Application) {
    app.post("/api-keys").json(new_key()).await.assert_status(401);
}

#[laravel::test]
async fn a_person_can_have_more_keys_than_the_former_limit(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;

    for _ in 0..11 {
        app.post("/api-keys")
            .json(new_key())
            .with_cookies_from(&login)
            .await
            .assert_ok();
    }

    assert_eq!(ApiToken::query().count().await.unwrap(), 11);
}

#[laravel::test]
async fn expired_keys_can_still_be_rotated_until_they_are_pruned(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    app.post("/api-keys")
        .json(new_key())
        .with_cookies_from(&login)
        .await
        .assert_ok();
    let mut key = ApiToken::query().first().await.unwrap().unwrap();
    let expires_at = Some(laravel::now().timestamp() - 1.hours());
    laravel::model::update!(key { expires_at }).await.unwrap();

    app.get("/en/api")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .has_count("apiKeys", 1);
    app.post(format!("/api-keys/{}/rotate", key.id))
        .with_cookies_from(&login)
        .await
        .assert_ok();

    assert_eq!(ApiToken::query().count().await.unwrap(), 1);
}

#[laravel::test]
async fn a_rotated_key_replaces_the_old_one(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    app.post("/api-keys")
        .json(new_key())
        .with_cookies_from(&login)
        .await
        .assert_ok();
    let old = ApiToken::query().first().await.unwrap().unwrap();

    app.post(format!("/api-keys/{}/rotate", old.id))
        .with_cookies_from(&login)
        .await
        .assert_ok();

    let keys = ApiToken::query().get().await.unwrap();
    assert_eq!(keys.len(), 1);
    assert_ne!(keys[0].id, old.id);
    assert_ne!(keys[0].token, old.token);
    assert_eq!(keys[0].name, "CI");
    assert!(keys[0].expires_at.is_some());
    app.post("/api-keys/999999/rotate")
        .with_cookies_from(&login)
        .await
        .assert_status(404);
}

#[laravel::test]
async fn a_key_can_be_revoked_only_by_its_owner(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    app.post("/api-keys")
        .json(new_key())
        .with_cookies_from(&login)
        .await
        .assert_ok();
    let key = ApiToken::query().first().await.unwrap().unwrap();

    let _other = social::fake().with(
        Provider::new("discord"),
        social::User::fake("222").raw(json!({ "username": "owl", "discriminator": "0" })),
    );
    let other_login = app.get("/oauth/callback/discord").await;
    app.delete(format!("/api-keys/{}", key.id))
        .with_cookies_from(&other_login)
        .await
        .assert_status(404);
    assert_eq!(ApiToken::query().count().await.unwrap(), 1);

    app.delete(format!("/api-keys/{}", key.id))
        .with_cookies_from(&login)
        .await
        .assert_redirect();
    assert_eq!(ApiToken::query().count().await.unwrap(), 0);
}
