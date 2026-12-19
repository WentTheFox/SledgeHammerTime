use app::models::{CrowdinUser, DiscordUser, GithubUser, User};
use laravel::auth::social::{self, Provider};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

/// With client credentials for every provider, so a callback is checked by the real flow instead of a 404
fn with_credentials() -> Application {
    app::testing::configure()
        .with_envs([
            ("DISCORD_CLIENT_ID", "1"),
            ("DISCORD_CLIENT_SECRET", "secret"),
            ("DISCORD_AUTH_CLIENT_ID", "1"),
            ("DISCORD_AUTH_CLIENT_SECRET", "secret"),
        ])
        .create()
}

fn discord_login() -> social::SocialFake {
    social::fake().with(
        Provider::new("discord"),
        social::User::fake("1234567890")
            .raw(json!({ "username": "fox", "global_name": "The Fox", "discriminator": "0", "avatar": null })),
    )
}

#[laravel::test]
async fn logging_in_with_discord_creates_the_account_once(app: Application) {
    let _social = discord_login();

    let first = app.get("/oauth/callback/discord").await;
    first.assert_redirect_to("/");

    let info = app.get("/frontend/user-info").with_cookies_from(&first).await;
    info.assert_ok();
    assert_eq!(info.json()["name"], "The Fox");

    app.get("/oauth/callback/discord").await.assert_redirect_to("/");

    assert_eq!(User::query().count().await.unwrap(), 1);
    assert_eq!(DiscordUser::query().count().await.unwrap(), 1);
}

#[laravel::test]
async fn guests_have_no_user_info(app: Application) {
    let response = app.get("/frontend/user-info").await;

    response.assert_ok();
    assert!(response.json().is_null());
}

#[laravel::test]
async fn logging_out_ends_the_session(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;

    let logout = app.post("/logout").with_cookies_from(&login).await;
    logout.assert_redirect_to("/");

    let info = app.get("/frontend/user-info").with_cookies_from(&logout).await;
    assert!(info.json().is_null());
}

#[laravel::test]
async fn logging_out_from_an_inertia_page_loads_the_home_page_anew(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;

    let logout = app
        .post("/logout")
        .header("x-inertia", "true")
        .with_cookies_from(&login)
        .await;

    logout.assert_status(409).assert_header("x-inertia-location", "/");
}

#[laravel::test]
async fn the_frameworks_default_callback_path_logs_in_too(app: Application) {
    let _social = discord_login();

    let login = app.get("/auth/discord/callback").await;
    login.assert_redirect_to("/");

    let info = app.get("/frontend/user-info").with_cookies_from(&login).await;
    assert_eq!(info.json()["name"], "The Fox");
}

#[laravel::test]
async fn a_logged_in_user_adds_another_discord_account(app: Application) {
    let first = social::fake().with(
        Provider::new("discord"),
        social::User::fake("111").raw(json!({ "username": "fox", "discriminator": "0" })),
    );
    let login = app.get("/oauth/callback/discord").await;
    drop(first);
    let login = app
        .post("/profile/account-links/discord")
        .with_cookies_from(&login)
        .await;

    let _second = social::fake().with(
        Provider::new("discord-auth"),
        social::User::fake("222").raw(json!({ "username": "kit", "discriminator": "0" })),
    );
    app.get("/oauth/callback-auth/discord")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/en/profile");

    assert_eq!(User::query().count().await.unwrap(), 1);
    let accounts = DiscordUser::query().get().await.unwrap();
    assert_eq!(accounts.len(), 2);
    assert_eq!(accounts[0].user_id, accounts[1].user_id);
}

#[laravel::test]
async fn adding_an_account_needs_a_login(app: Application) {
    let _social = social::fake().with(
        Provider::new("discord-auth"),
        social::User::fake("222").raw(json!({ "username": "kit", "discriminator": "0" })),
    );

    app.get("/oauth/callback-auth/discord").await.assert_status(403);
}

#[laravel::test]
async fn a_logged_in_user_links_a_crowdin_account(app: Application) {
    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);
    let login = app
        .post("/profile/account-links/crowdin")
        .with_cookies_from(&login)
        .await;

    let _crowdin = social::fake().with(
        Provider::new("crowdin"),
        social::User::fake("55").name("ada").raw(json!({})),
    );
    app.get("/oauth/callback-auth/crowdin")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/en/profile");

    let page = app
        .get("/en/profile")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia();
    page.has_count("crowdinUsers", 1)
        .equals("crowdinUsers.0.username", "ada");
}

#[laravel::test]
async fn crowdin_can_return_to_the_default_callback_path(app: Application) {
    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);
    let login = app
        .post("/profile/account-links/crowdin")
        .with_cookies_from(&login)
        .await;

    let _crowdin = social::fake().with(
        Provider::new("crowdin"),
        social::User::fake("55").name("ada").raw(json!({})),
    );
    app.get("/auth/crowdin/callback")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/en/profile");
    app.get("/auth/gitlab/callback")
        .with_cookies_from(&login)
        .await
        .assert_status(404);
}

#[laravel::test]
async fn unknown_providers_cannot_be_added(app: Application) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;

    app.get("/oauth/callback-auth/gitlab")
        .with_cookies_from(&login)
        .await
        .assert_status(404);
}

#[laravel::test(app = with_credentials)]
async fn a_callback_this_visitor_did_not_start_is_not_a_login(app: Application) {
    let response = app.get("/oauth/callback/discord?code=someone-elses&state=forged").await;

    response.assert_redirect_to("/");
    assert_eq!(User::query().count().await.unwrap(), 0);
    assert_eq!(DiscordUser::query().count().await.unwrap(), 0);
}

#[laravel::test(app = with_credentials)]
async fn a_linking_callback_this_visitor_did_not_start_flashes_why_on_the_profile(app: Application) {
    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);
    let login = app
        .post("/profile/account-links/discord")
        .with_cookies_from(&login)
        .await;

    let response = app
        .get("/oauth/callback-auth/discord?code=someone-elses&state=forged")
        .with_cookies_from(&login)
        .await;
    response.assert_redirect_to("/en/profile");

    app.get("/en/profile")
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .flash("accountLinkError", "expired");
    assert_eq!(DiscordUser::query().count().await.unwrap(), 1);
}

#[laravel::test]
async fn an_account_of_another_person_is_not_moved_to_the_one_linking_it(app: Application) {
    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);
    let login = app
        .post("/profile/account-links/discord")
        .with_cookies_from(&login)
        .await;
    let someone = User::factory().create().await.unwrap();
    create!(DiscordUser {
        id: 222_i64,
        name: "kit",
        discriminator: "0",
        user_id: Some(someone.id)
    })
    .await
    .unwrap();
    create!(CrowdinUser {
        id: 55_i64,
        username: "ada",
        user_id: Some(someone.id)
    })
    .await
    .unwrap();

    let _discord = social::fake().with(
        Provider::new("discord-auth"),
        social::User::fake("222").raw(json!({ "username": "kit", "discriminator": "0" })),
    );
    let discord = app.get("/oauth/callback-auth/discord").with_cookies_from(&login).await;
    discord.assert_redirect_to("/en/profile");
    app.get("/en/profile")
        .with_cookies_from(&discord)
        .await
        .assert_inertia()
        .flash("accountLinkError", "linkedElsewhere");

    let login = app
        .post("/profile/account-links/crowdin")
        .with_cookies_from(&discord)
        .await;
    let _crowdin = social::fake().with(
        Provider::new("crowdin"),
        social::User::fake("55").name("ada").raw(json!({})),
    );
    let crowdin = app.get("/auth/crowdin/callback").with_cookies_from(&login).await;
    app.get("/en/profile")
        .with_cookies_from(&crowdin)
        .await
        .assert_inertia()
        .flash("accountLinkError", "linkedElsewhere");

    let discord_user = DiscordUser::first_where(DiscordUser::id.eq(222))
        .await
        .unwrap()
        .unwrap();
    let crowdin_user = CrowdinUser::first_where(CrowdinUser::id.eq(55)).await.unwrap().unwrap();
    assert_eq!(discord_user.user_id, Some(someone.id));
    assert_eq!(crowdin_user.user_id, Some(someone.id));
}

#[laravel::test]
async fn an_account_whose_owner_no_longer_exists_can_be_linked(app: Application) {
    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);
    let login = app
        .post("/profile/account-links/discord")
        .with_cookies_from(&login)
        .await;
    let user = User::query().first().await.unwrap().unwrap();
    create!(DiscordUser {
        id: 222_i64,
        name: "kit",
        discriminator: "0",
        user_id: Some(
            "9e107d9d-372b-4b4c-8b33-000000000001"
                .parse::<laravel::str::Uuid>()
                .unwrap()
        )
    })
    .await
    .ok();

    let _second = social::fake().with(
        Provider::new("discord-auth"),
        social::User::fake("222").raw(json!({ "username": "kit", "discriminator": "0" })),
    );
    app.get("/oauth/callback-auth/discord")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/en/profile");

    let linked = DiscordUser::first_where(DiscordUser::id.eq(222))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(linked.user_id, Some(user.id));
}

fn discord_account(provider: &'static str, id: &str) -> social::SocialFake {
    social::fake().with(
        Provider::new(provider),
        social::User::fake(id).raw(json!({ "username": "kit", "discriminator": "0" })),
    )
}

#[laravel::test]
async fn the_login_callback_never_links_to_whoever_is_logged_in(app: Application) {
    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);
    let owner = User::query().first().await.unwrap().unwrap();

    let _second = discord_account("discord", "222");
    app.get("/oauth/callback/discord")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/");

    assert!(DiscordUser::find(222).await.unwrap().is_none());
    assert_eq!(User::query().count().await.unwrap(), 1);
    assert_eq!(User::query().first().await.unwrap().unwrap().id, owner.id);
}

#[laravel::test]
async fn a_discord_account_is_not_linked_unless_linking_was_started_from_the_profile(app: Application) {
    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);

    let _second = discord_account("discord-auth", "222");
    app.get("/oauth/callback-auth/discord")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/en/profile");

    assert!(DiscordUser::find(222).await.unwrap().is_none());
}

#[laravel::test]
async fn a_crowdin_account_is_not_linked_unless_linking_was_started_from_the_profile(app: Application) {
    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);

    let _crowdin = social::fake().with(
        Provider::new("crowdin"),
        social::User::fake("55").name("ada").raw(json!({})),
    );
    app.get("/oauth/callback-auth/crowdin").with_cookies_from(&login).await;
    app.get("/auth/crowdin/callback").with_cookies_from(&login).await;

    assert!(CrowdinUser::find(55).await.unwrap().is_none());
}

#[laravel::test]
async fn a_plain_link_cannot_start_linking(app: Application) {
    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);

    for provider in ["discord", "crowdin"] {
        app.get(format!("/en/oauth/redirect/{provider}"))
            .with_cookies_from(&login)
            .await
            .assert_redirect_to("/en/profile");
    }
}

#[laravel::test]
async fn linking_started_by_one_person_does_not_finish_for_another(app: Application) {
    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);
    let start = app
        .post("/profile/account-links/discord")
        .with_cookies_from(&login)
        .await;
    let logged_out = app.post("/logout").with_cookies_from(&start).await;

    let other = discord_account("discord", "333");
    let switched = app.get("/oauth/callback/discord").with_cookies_from(&logged_out).await;
    drop(other);

    let _second = discord_account("discord-auth", "222");
    app.get("/oauth/callback-auth/discord")
        .with_cookies_from(&switched)
        .await;

    assert!(DiscordUser::find(222).await.unwrap().is_none());
}

#[laravel::test]
async fn one_start_links_one_account(app: Application) {
    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);
    let started = app
        .post("/profile/account-links/discord")
        .with_cookies_from(&login)
        .await;

    let second = discord_account("discord-auth", "222");
    let linked = app
        .get("/oauth/callback-auth/discord")
        .with_cookies_from(&started)
        .await;
    drop(second);
    assert!(DiscordUser::find(222).await.unwrap().is_some());

    let _third = discord_account("discord-auth", "333");
    app.get("/oauth/callback-auth/discord").with_cookies_from(&linked).await;
    assert!(DiscordUser::find(333).await.unwrap().is_none());
}

#[laravel::test]
async fn the_profile_button_is_sent_on_to_the_provider_with_a_full_page_visit(app: Application) {
    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);

    app.post("/profile/account-links/discord")
        .header("x-inertia", "true")
        .with_cookies_from(&login)
        .await
        .assert_status(409)
        .assert_header("x-inertia-location", "/en/oauth/redirect/discord");
}

fn github_account() -> social::SocialFake {
    social::fake().with(
        Provider::new("github"),
        social::User::fake("65928584").raw(json!({ "login": "kev-renamed", "name": "Kevin" })),
    )
}

#[laravel::test]
async fn a_linked_github_account_updates_the_contributor_credits(app: Application) {
    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);

    let home = app
        .get("/en/profile")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia();
    home.has_count("githubUsers", 0)
        .equals("contributors.1.login", "thatkev");

    let login = app
        .post("/profile/account-links/github")
        .with_cookies_from(&login)
        .await;
    let _github = github_account();
    app.get("/oauth/callback-auth/github")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/en/profile");

    let page = app
        .get("/en/profile")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia();
    page.has_count("githubUsers", 1)
        .equals("contributors.1.login", "kev-renamed")
        .equals("contributors.1.name", "Kevin")
        .equals("contributors.1.url", "https://github.com/kev-renamed");

    app.delete("/profile/github-users/65928584")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/en/profile");
    assert_eq!(GithubUser::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn a_github_account_is_not_linked_unless_linking_was_started_from_the_profile(app: Application) {
    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);

    let _github = github_account();
    app.get("/oauth/callback-auth/github")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/en/profile");

    assert_eq!(GithubUser::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn a_github_account_of_another_person_cannot_be_taken_or_unlinked(app: Application) {
    let owner = create!(User { name: "owner" }).await.unwrap();
    create!(GithubUser {
        id: 65928584,
        login: "thatkev",
        name: None::<&str>,
        user_id: owner.id
    })
    .await
    .unwrap();

    let first = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    drop(first);
    let login = app
        .post("/profile/account-links/github")
        .with_cookies_from(&login)
        .await;

    let _github = github_account();
    let github = app.get("/oauth/callback-auth/github").with_cookies_from(&login).await;
    github.assert_redirect_to("/en/profile");
    app.get("/en/profile")
        .with_cookies_from(&github)
        .await
        .assert_inertia()
        .flash("accountLinkError", "linkedElsewhere");

    app.delete("/profile/github-users/65928584")
        .with_cookies_from(&login)
        .await
        .assert_status(404);

    let account = GithubUser::first_where(GithubUser::id.eq(65928584))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(account.user_id, owner.id);
    assert_eq!(account.login, "thatkev");
}

fn with_github_credentials() -> Application {
    app::testing::configure()
        .with_envs([("GITHUB_CLIENT_ID", "1"), ("GITHUB_CLIENT_SECRET", "secret")])
        .create()
}

async fn assert_github_linking_offered(app: &Application, offered: bool) {
    let _social = discord_login();
    let login = app.get("/oauth/callback/discord").await;
    app.get("/en/profile")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("githubLinkingEnabled", offered);
}

#[laravel::test(app = with_github_credentials)]
async fn github_linking_is_offered_when_the_credentials_are_set(app: Application) {
    assert_github_linking_offered(&app, true).await;
}

fn without_github_credentials() -> Application {
    app::testing::configure()
        .with_envs([("GITHUB_CLIENT_ID", ""), ("GITHUB_CLIENT_SECRET", "")])
        .create()
}

#[laravel::test(app = without_github_credentials)]
async fn github_linking_is_not_offered_without_the_credentials(app: Application) {
    assert_github_linking_offered(&app, false).await;
}
