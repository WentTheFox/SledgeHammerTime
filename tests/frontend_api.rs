use app::models::{CrowdinUser, Translator, User};
use laravel::auth::social::{self, Provider};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

fn discord_login(id: &str) -> social::SocialFake {
    social::fake().with(
        Provider::new("discord"),
        social::User::fake(id).raw(json!({ "username": "fox", "discriminator": "0" })),
    )
}

#[laravel::test]
async fn a_language_reports_its_progress_and_credits(app: Application) {
    let user = User::factory().create().await.unwrap();
    create!(CrowdinUser {
        id: 7,
        username: "ada",
        full_name: "Ada L",
        avatar_url: None::<&str>,
        user_id: user.id
    })
    .await
    .unwrap();
    create!(Translator {
        project_id: 0,
        crowdin_user_id: 7,
        language_code: "de",
        translated: 3,
        approved: 0,
        voted: 0
    })
    .await
    .unwrap();

    app.get("/frontend/translation-progress/de")
        .await
        .assert_ok()
        .assert_json_path("credits.0.displayName", "Ada L");
}

#[laravel::test]
async fn an_unknown_language_has_no_progress_or_credits(app: Application) {
    let body = app.get("/frontend/translation-progress/xx").await.assert_ok().json();
    assert_eq!(body, json!({ "credits": [], "progress": null }));
}

#[laravel::test]
async fn linked_accounts_can_be_looked_up_by_their_owner(app: Application) {
    let _social = discord_login("111");
    let login = app.get("/oauth/callback/discord").await;
    let owner = User::query().first().await.unwrap().unwrap();
    create!(CrowdinUser {
        id: 7,
        username: "ada",
        full_name: "Ada L",
        avatar_url: None::<&str>,
        user_id: owner.id
    })
    .await
    .unwrap();

    app.get("/frontend/local-user-info/discord/111?stale_at=2020-01-01T00:00:00Z")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_json_path("id", "111");
    app.get("/frontend/local-user-info/crowdin/7?stale_at=2020-01-01T00:00:00Z")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_json_path("username", "ada");
    app.get("/frontend/local-user-info/github/7?stale_at=2020-01-01T00:00:00Z")
        .with_cookies_from(&login)
        .await
        .assert_status(404);
    app.get("/frontend/local-user-info/crowdin/8?stale_at=2020-01-01T00:00:00Z")
        .with_cookies_from(&login)
        .await
        .assert_status(404);
}

#[laravel::test]
async fn accounts_of_other_people_stay_private(app: Application) {
    let _social = discord_login("111");
    let owner_login = app.get("/oauth/callback/discord").await;
    let _other = discord_login("222");
    let other_login = app.get("/oauth/callback/discord").await;
    drop(owner_login);

    app.get("/frontend/local-user-info/discord/111?stale_at=2020-01-01T00:00:00Z")
        .with_cookies_from(&other_login)
        .await
        .assert_status(403);
    app.get("/frontend/local-user-info/discord/111?stale_at=2020-01-01T00:00:00Z")
        .await
        .assert_status(401);
}
