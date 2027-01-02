use app::models::{ApiToken, CrowdinUser, DiscordUser, Setting, User};
use laravel::auth::social::{self, Provider};
use laravel::db;
use laravel::http::client;
use laravel::model::create;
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
    app.get("/profile").await.assert_redirect_to("/en/login");
    app.get("/profile")
        .header("accept-language", "hu")
        .await
        .assert_redirect_to("/en/login");
    app.get("/en/profile").await.assert_redirect_to("/en/login");
    app.get("/hu/profile").await.assert_redirect_to("/hu/login");
}

#[laravel::test]
async fn the_page_lists_the_connected_discord_accounts(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;

    let page = app
        .get("/en/profile")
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
        .assert_redirect_to("/en/profile");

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

fn second_discord_account() -> social::SocialFake {
    social::fake().with(
        Provider::new("discord-auth"),
        social::User::fake("222").raw(json!({ "username": "kit", "discriminator": "0" })),
    )
}

#[laravel::test]
async fn deleting_the_account_removes_its_api_keys_and_the_settings_of_its_discord_accounts(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    let user = User::query().first().await.unwrap().unwrap();
    create!(Setting {
        setting: "format",
        value: json!("R"),
        discord_user_id: 111_i64
    })
    .await
    .unwrap();
    app::testing::token_for(&user, "secret", &["settings:read"]).await;

    app.delete("/profile")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/");

    assert_eq!(ApiToken::query().count().await.unwrap(), 0);
    assert_eq!(Setting::query().count().await.unwrap(), 0);
    assert_eq!(DiscordUser::query().count().await.unwrap(), 1);
}

#[laravel::test]
async fn a_discord_account_can_be_unlinked_while_another_stays(app: Application) {
    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);
    let _second = second_discord_account();
    let started = app
        .post("/profile/account-links/discord")
        .with_cookies_from(&login)
        .await;
    app.get("/oauth/callback-auth/discord")
        .with_cookies_from(&started)
        .await;
    create!(Setting {
        setting: "format",
        value: json!("R"),
        discord_user_id: 222_i64
    })
    .await
    .unwrap();

    app.delete("/profile/discord-users/222")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/en/profile");

    let unlinked = DiscordUser::first_where(DiscordUser::id.eq(222))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(unlinked.user_id, None);
    assert_eq!(Setting::query().count().await.unwrap(), 1);
    let staying = DiscordUser::first_where(DiscordUser::id.eq(111))
        .await
        .unwrap()
        .unwrap();
    assert!(staying.user_id.is_some());
}

#[laravel::test]
async fn the_only_discord_account_cannot_be_unlinked(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;

    app.delete("/profile/discord-users/111")
        .with_cookies_from(&login)
        .await
        .assert_status(403);

    let account = DiscordUser::query().first().await.unwrap().unwrap();
    assert!(account.user_id.is_some());
}

#[laravel::test]
async fn accounts_of_other_people_and_guests_cannot_be_unlinked(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    let someone = User::factory().create().await.unwrap();
    create!(DiscordUser {
        id: 333_i64,
        name: "other",
        discriminator: "0",
        user_id: Some(someone.id)
    })
    .await
    .unwrap();
    create!(CrowdinUser {
        id: 444_i64,
        username: "translator",
        user_id: Some(someone.id)
    })
    .await
    .unwrap();

    app.delete("/profile/discord-users/333")
        .with_cookies_from(&login)
        .await
        .assert_status(404);
    app.delete("/profile/crowdin-users/444")
        .with_cookies_from(&login)
        .await
        .assert_status(404);
    app.delete("/profile/discord-users/111").await.assert_status(401);
    app.delete("/profile/crowdin-users/444").await.assert_status(401);

    assert_eq!(
        DiscordUser::first_where(DiscordUser::id.eq(333))
            .await
            .unwrap()
            .unwrap()
            .user_id,
        Some(someone.id)
    );
    assert_eq!(
        CrowdinUser::first_where(CrowdinUser::id.eq(444))
            .await
            .unwrap()
            .unwrap()
            .user_id,
        Some(someone.id)
    );
}

#[laravel::test]
async fn a_crowdin_account_can_be_unlinked(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    let user = User::query().first().await.unwrap().unwrap();
    create!(CrowdinUser {
        id: 444_i64,
        username: "translator",
        user_id: Some(user.id)
    })
    .await
    .unwrap();

    app.delete("/profile/crowdin-users/444")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/en/profile");

    let account = CrowdinUser::first_where(CrowdinUser::id.eq(444))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(account.user_id, None);
}

fn with_discord_credentials() -> Application {
    app::testing::configure()
        .with_envs([
            ("DISCORD_CLIENT_ID", "client-id"),
            ("DISCORD_CLIENT_SECRET", "client-secret"),
        ])
        .create()
}

#[laravel::test]
async fn the_token_an_account_was_linked_with_is_kept(app: Application) {
    let _social = discord_login();
    app.get("/oauth/callback/discord").await;

    let account = DiscordUser::query().first().await.unwrap().unwrap();
    assert!(laravel::crypt::decrypt_string(account.access_token.as_deref().unwrap()).is_ok());
}

#[laravel::test(app = with_discord_credentials)]
async fn unlinking_a_discord_account_revokes_its_token_with_discord(app: Application) {
    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);
    let _second = second_discord_account();
    let started = app
        .post("/profile/account-links/discord")
        .with_cookies_from(&login)
        .await;
    app.get("/oauth/callback-auth/discord")
        .with_cookies_from(&started)
        .await;
    let linked = DiscordUser::first_where(DiscordUser::id.eq(222))
        .await
        .unwrap()
        .unwrap();
    let (value, hint) = match (&linked.refresh_token, &linked.access_token) {
        (Some(refresh), _) => (refresh.clone(), "refresh_token"),
        (None, Some(access)) => (access.clone(), "access_token"),
        _ => panic!("the token was kept"),
    };
    let http = client::fake().with("discord.com/api/oauth2/token/revoke", json!({}));
    let value = laravel::crypt::decrypt_string(&value).unwrap();

    app.delete("/profile/discord-users/222")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/en/profile");

    http.assert_sent(|request| {
        let sent = request.data();
        sent["token"] == value.as_str()
            && sent["token_type_hint"] == hint
            && sent["client_id"] == "client-id"
            && sent["client_secret"] == "client-secret"
    });
    let unlinked = DiscordUser::first_where(DiscordUser::id.eq(222))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(unlinked.user_id, None);
    assert!(unlinked.access_token.is_none() && unlinked.refresh_token.is_none());
}

#[laravel::test(app = with_discord_credentials)]
async fn deleting_the_account_revokes_the_tokens_of_its_discord_accounts(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    let http = client::fake().with("discord.com/api/oauth2/token/revoke", json!({}));

    app.delete("/profile")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/");

    http.assert_sent(|request| request.url().contains("oauth2/token/revoke"));
    let account = DiscordUser::query().first().await.unwrap().unwrap();
    assert_eq!(account.user_id, None);
    assert!(account.access_token.is_none() && account.refresh_token.is_none());
}

#[laravel::test(app = with_discord_credentials)]
async fn a_failed_revocation_does_not_block_unlinking(app: Application) {
    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);
    let _second = second_discord_account();
    let started = app
        .post("/profile/account-links/discord")
        .with_cookies_from(&login)
        .await;
    app.get("/oauth/callback-auth/discord")
        .with_cookies_from(&started)
        .await;
    let _http = client::fake().with("discord.com/api/oauth2/token/revoke", client::response().status(500));

    app.delete("/profile/discord-users/222")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/en/profile");

    let unlinked = DiscordUser::first_where(DiscordUser::id.eq(222))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(unlinked.user_id, None);
    assert!(unlinked.access_token.is_none() && unlinked.refresh_token.is_none());
}

#[laravel::test]
async fn without_client_credentials_nothing_is_sent_to_discord(app: Application) {
    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);
    let _second = second_discord_account();
    let started = app
        .post("/profile/account-links/discord")
        .with_cookies_from(&login)
        .await;
    app.get("/oauth/callback-auth/discord")
        .with_cookies_from(&started)
        .await;
    let http = client::fake();

    app.delete("/profile/discord-users/222")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/en/profile");

    http.assert_nothing_sent();
}

#[laravel::test(app = with_discord_credentials)]
async fn tokens_the_php_app_stored_are_revoked_and_cleared_too(app: Application) {
    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);
    let _second = second_discord_account();
    let started = app
        .post("/profile/account-links/discord")
        .with_cookies_from(&login)
        .await;
    app.get("/oauth/callback-auth/discord")
        .with_cookies_from(&started)
        .await;
    let access = laravel::crypt::encrypt_string("legacy-access").unwrap();
    let refresh = laravel::crypt::encrypt_string("legacy-refresh").unwrap();
    db::query!("UPDATE discord_users SET access_token = {access}, refresh_token = {refresh} WHERE id = 222")
        .statement()
        .await
        .unwrap();
    let http = client::fake().with("discord.com/api/oauth2/token/revoke", json!({}));

    app.delete("/profile/discord-users/222")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/en/profile");

    http.assert_sent(|request| {
        request.data()["token"] == "legacy-refresh" && request.data()["token_type_hint"] == "refresh_token"
    });
    #[derive(db::FromRow)]
    struct Left {
        access_token: Option<String>,
        refresh_token: Option<String>,
    }
    let left = db::query!("SELECT access_token, refresh_token FROM discord_users WHERE id = 222")
        .select_as::<Left>()
        .await
        .unwrap();
    assert!(left[0].access_token.is_none() && left[0].refresh_token.is_none());
}

#[laravel::test]
async fn unlinking_a_crowdin_account_clears_the_tokens_the_php_app_stored(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    let owner = DiscordUser::query().first().await.unwrap().unwrap().user_id.unwrap();
    create!(CrowdinUser {
        id: 777_i64,
        username: "translator",
        user_id: Some(owner)
    })
    .await
    .unwrap();
    db::query!("UPDATE crowdin_users SET access_token = 'a', refresh_token = 'b', scopes = 'c' WHERE id = 777")
        .statement()
        .await
        .unwrap();

    app.delete("/profile/crowdin-users/777")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/en/profile");

    #[derive(db::FromRow)]
    struct Left {
        access_token: Option<String>,
        scopes: Option<String>,
    }
    let left = db::query!("SELECT access_token, scopes FROM crowdin_users WHERE id = 777")
        .select_as::<Left>()
        .await
        .unwrap();
    assert!(left[0].access_token.is_none() && left[0].scopes.is_none());
}
