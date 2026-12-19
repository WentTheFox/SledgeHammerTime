use app::models::{CrowdinUser, DiscordUser};
use laravel::auth::social::{self, Provider};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

fn configured() -> Application {
    app::testing::configure()
        .with_envs([
            ("DISCORD_BOT_TOKEN", "discord-secret"),
            ("CROWDIN_API_KEY", "crowdin-secret"),
            ("CROWDIN_PROJECT_ID", "5"),
        ])
        .create()
}

fn discord_login() -> social::SocialFake {
    social::fake().with(
        Provider::new("discord"),
        social::User::fake("111").raw(json!({ "username": "fox", "global_name": "The Fox", "discriminator": "0" })),
    )
}

#[laravel::test(app = configured)]
async fn a_discord_account_is_refreshed_from_discord(app: Application) {
    let http = client::fake().with(
        "discord.com/api/v10/users/42",
        json!({ "id": "42", "username": "owl", "global_name": "The Owl", "discriminator": "0", "avatar": "abc" }),
    );

    app.command("user-info:refresh 42 discord").await.assert_successful();

    let account = DiscordUser::find(42).await.unwrap().unwrap();
    assert_eq!(account.display_name.as_deref(), Some("The Owl"));
    assert_eq!(account.avatar.as_deref(), Some("abc"));
    http.assert_sent(|request| request.has_header("authorization", "Bot discord-secret"));
}

#[laravel::test(app = configured)]
async fn a_crowdin_account_is_refreshed_from_crowdin(app: Application) {
    create!(CrowdinUser {
        id: 7,
        username: "old",
        full_name: None::<&str>,
        avatar_url: None::<&str>,
        user_id: None::<laravel::str::Uuid>
    })
    .await
    .unwrap();
    let _http = client::fake().with(
        "crowdin.com/api/v2/projects/5/members/7",
        json!({ "data": { "id": "7", "username": "ada", "fullName": "Ada L", "avatarUrl": "https://example.com/a.png" } }),
    );

    app.command("user-info:refresh 7 crowdin").await.assert_successful();

    let account = CrowdinUser::find(7).await.unwrap().unwrap();
    assert_eq!(
        (account.username.as_str(), account.full_name.as_deref()),
        ("ada", Some("Ada L"))
    );
}

#[laravel::test]
async fn an_unknown_provider_is_refused(app: Application) {
    app.command("user-info:refresh 1 github").await.assert_failed();
}

#[laravel::test(app = configured)]
async fn an_old_account_is_refreshed_when_the_profile_opens(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    laravel::db::query!("UPDATE discord_users SET updated_at = now() - interval '2 hours'")
        .update()
        .await
        .unwrap();
    let _http = client::fake().with(
        "discord.com/api/v10/users/111",
        json!({ "id": "111", "username": "fox", "global_name": "The Renamed Fox", "discriminator": "0" }),
    );
    let before = "2020-01-01T00:00:00Z";

    let page = app
        .get("/en/profile")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia();
    page.component("Profile/IndexComponent").has("discordUsers.0.staleAt");

    app.get(format!("/frontend/local-user-info/discord/111?stale_at={before}"))
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_json_path("name", "The Renamed Fox");
    app.get("/frontend/local-user-info/discord/111?stale_at=2999-01-01T00:00:00Z")
        .with_cookies_from(&login)
        .await
        .assert_status(404);
}

#[laravel::test]
async fn the_poll_needs_a_valid_stale_at(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;

    app.get("/frontend/local-user-info/discord/111")
        .with_cookies_from(&login)
        .await
        .assert_status(422);
    app.get("/frontend/local-user-info/discord/111?stale_at=soon")
        .with_cookies_from(&login)
        .await
        .assert_status(422);
}
