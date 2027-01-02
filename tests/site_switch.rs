use app::models::User;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn with_secret() -> Application {
    app::testing::configure()
        .with_env("SITE_SWITCH_SECRET", "switch-secret")
        .create()
}

#[laravel::test(app = with_secret)]
async fn a_signed_in_user_gets_a_ticket_naming_them(app: Application) {
    let user = User::factory().create().await.unwrap();

    let response = app
        .post("/frontend/site-switch")
        .acting_as(&user)
        .json(json!({ "path": "/en/profile" }))
        .await;

    let body = response.assert_ok().json();
    assert_eq!(body["url"], "https://beta.hammertime.cyou/site-switch");
    let (payload, signature) = body["ticket"].as_str().unwrap().split_once('.').unwrap();
    assert_eq!(signature.len(), 64);
    let claims: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(payload).unwrap()).unwrap();
    assert_eq!(claims["sub"], user.id.to_string());
    assert_eq!(claims["path"], "/en/profile");
}

#[laravel::test(app = with_secret)]
async fn a_guest_gets_no_ticket(app: Application) {
    let response = app.post("/frontend/site-switch").json(json!({ "path": "/en" })).await;

    assert!(!response.status().is_success());
}

#[laravel::test]
async fn there_are_no_tickets_without_a_secret(app: Application) {
    let user = User::factory().create().await.unwrap();

    let response = app
        .post("/frontend/site-switch")
        .acting_as(&user)
        .json(json!({ "path": "/en" }))
        .await;

    response.assert_not_found();
}
