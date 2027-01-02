use app::models::{
    BOT_ENDPOINTS, ContributorCreditOverride, ContributorCreditOverrideProposal, DiscordUser, GithubUser, User,
};
use app::support::github;
use laravel::auth::social::{self, Provider};
use laravel::http::client;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const CONTRIBUTOR: i64 = 65_928_584;
const DEVELOPER: i64 = 81_610_442;

fn discord_login() -> social::SocialFake {
    social::fake().with(
        Provider::new("discord"),
        social::User::fake("111").raw(json!({ "username": "fox", "discriminator": "0" })),
    )
}

/// A logged-in person who linked the given GitHub account
async fn signed_in_as(app: &Application, github_id: i64, login: &str) -> (TestResponse, User) {
    let response = app.get("/oauth/callback/discord").await;
    let user = User::query().first().await.unwrap().unwrap();
    create!(GithubUser {
        id: github_id,
        login: login,
        name: None::<&str>,
        user_id: user.id
    })
    .await
    .unwrap();

    (response, user)
}

async fn submit(app: &Application, login: &TestResponse, github_id: i64, body: Value) -> TestResponse {
    app.put(format!("/contributor-credits/{github_id}"))
        .json(body)
        .header("accept", "application/json")
        .with_cookies_from(login)
        .await
}

async fn approve(app: &Application, user: &User) {
    let mut reviewer = User::first_where(User::id.eq(user.id)).await.unwrap().unwrap();
    update!(reviewer { horizon_access: true }).await.unwrap();
    let account = DiscordUser::first_where(DiscordUser::id.eq(111)).await.unwrap();
    assert!(account.is_some());

    let proposal = ContributorCreditOverrideProposal::query()
        .first()
        .await
        .unwrap()
        .unwrap();
    let token = app::testing::token_for(&app::testing::console_user().await, "secret", &[BOT_ENDPOINTS]).await;
    app.post(format!("/api/credit-overrides/{}/review", proposal.id))
        .header("authorization", format!("Bearer {token}"))
        .json(json!({ "decision": "approve", "approver": { "id": 111 } }))
        .await
        .assert_ok()
        .assert_json_path("success", true);
}

async fn credit_of(login: &str) -> Option<Value> {
    github::contributors()
        .await
        .into_iter()
        .find(|person| person["login"] == login)
}

#[laravel::test]
async fn a_new_name_waits_for_a_reviewer(app: Application) {
    let _social = discord_login();
    let (login, user) = signed_in_as(&app, CONTRIBUTOR, "thatkev").await;

    submit(&app, &login, CONTRIBUTOR, json!({ "display_name": "Kev" }))
        .await
        .assert_redirect();
    assert_eq!(credit_of("thatkev").await.unwrap()["name"], Value::Null);

    submit(&app, &login, CONTRIBUTOR, json!({ "display_name": "Other" }))
        .await
        .assert_status(422);

    approve(&app, &user).await;
    assert_eq!(credit_of("thatkev").await.unwrap()["name"], "Kev");
    assert_eq!(ContributorCreditOverrideProposal::query().count().await.unwrap(), 0);
}

fn with_webhook() -> Application {
    app::testing::configure()
        .with_env("DISCORD_CREDITS_WEBHOOK_URL", "https://discord.test/webhook")
        .create()
}

#[laravel::test(app = with_webhook)]
async fn nothing_is_stored_when_the_reviewers_cannot_be_told(app: Application) {
    let _social = discord_login();
    let (login, _) = signed_in_as(&app, CONTRIBUTOR, "thatkev").await;
    let _http = client::fake().with("discord.test/*", 500);

    let response = submit(&app, &login, CONTRIBUTOR, json!({ "display_name": "Kev" })).await;
    response.assert_status(500);
    assert_eq!(ContributorCreditOverrideProposal::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn hiding_needs_no_review_and_survives_unlinking(app: Application) {
    let _social = discord_login();
    let (login, _) = signed_in_as(&app, CONTRIBUTOR, "thatkev").await;

    submit(&app, &login, CONTRIBUTOR, json!({ "hide": true }))
        .await
        .assert_redirect();
    assert!(credit_of("thatkev").await.is_none());

    GithubUser::query().delete().await.unwrap();
    assert!(credit_of("thatkev").await.is_none());
}

#[laravel::test]
async fn taking_an_approved_value_away_needs_no_review(app: Application) {
    let _social = discord_login();
    let (login, _) = signed_in_as(&app, CONTRIBUTOR, "thatkev").await;
    create!(ContributorCreditOverride {
        github_id: CONTRIBUTOR,
        display_name: "Kev",
        url: "https://example.com",
        ..
    })
    .await
    .unwrap();

    submit(&app, &login, CONTRIBUTOR, json!({ "display_name": "Kev" }))
        .await
        .assert_redirect();

    let credit = credit_of("thatkev").await.unwrap();
    assert_eq!(credit["name"], "Kev");
    assert_eq!(credit["url"], "https://github.com/thatkev");
    assert_eq!(ContributorCreditOverrideProposal::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn only_the_owner_of_a_credited_account_can_change_it(app: Application) {
    let _social = discord_login();
    let (login, _) = signed_in_as(&app, 424_242, "not-a-contributor").await;

    submit(&app, &login, 424_242, json!({ "display_name": "Me" }))
        .await
        .assert_status(403);
    submit(&app, &login, CONTRIBUTOR, json!({ "display_name": "Me" }))
        .await
        .assert_status(403);
}

#[laravel::test]
async fn the_main_developer_changes_the_developed_by_credit(app: Application) {
    let _social = discord_login();
    let (login, user) = signed_in_as(&app, DEVELOPER, "WentTheFox").await;
    assert_eq!(github::developer().await["name"], Value::Null);
    assert!(credit_of("WentTheFox").await.is_none());

    submit(
        &app,
        &login,
        DEVELOPER,
        json!({ "display_name": "Went", "url": "https://example.com" }),
    )
    .await
    .assert_redirect();
    approve(&app, &user).await;

    let credit = github::developer().await;
    assert_eq!(credit["name"], "Went");
    assert_eq!(credit["url"], "https://example.com");
    assert!(credit_of("WentTheFox").await.is_none());
}

#[laravel::test]
async fn the_main_developer_cannot_hide_the_credit(app: Application) {
    let _social = discord_login();
    let (login, _) = signed_in_as(&app, DEVELOPER, "WentTheFox").await;

    submit(&app, &login, DEVELOPER, json!({ "hide": true }))
        .await
        .assert_redirect();

    assert_eq!(ContributorCreditOverride::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn without_an_override_the_developer_is_credited_with_their_github_profile(_app: Application) {
    let credit = github::developer().await;

    assert_eq!(credit["url"], "https://github.com/WentTheFox");
    assert_eq!(
        credit["avatarUrl"],
        format!("https://avatars.githubusercontent.com/u/{DEVELOPER}?s=64")
    );
}

fn without_a_developer() -> Application {
    app::testing::configure().with_env("GITHUB_DEVELOPER_ID", "0").create()
}

#[laravel::test(app = without_a_developer)]
async fn without_a_main_developer_the_credit_is_the_sites_own(app: Application) {
    assert_eq!(
        github::developer().await["url"],
        app.config().section::<app::config::site::Site>().developer_url
    );
}

fn with_another_developer() -> Application {
    app::testing::configure()
        .with_env("GITHUB_DEVELOPER_ID", "65928584")
        .create()
}

#[laravel::test(app = with_another_developer)]
async fn the_main_developer_is_whoever_the_environment_names(_app: Application) {
    assert!(credit_of("thatkev").await.is_none());
    assert!(github::is_contributor(CONTRIBUTOR).await);
}

#[laravel::test]
async fn deleting_the_account_keeps_only_the_wish_to_be_hidden(app: Application) {
    let _social = discord_login();
    let (login, user) = signed_in_as(&app, CONTRIBUTOR, "thatkev").await;
    create!(ContributorCreditOverride {
        github_id: CONTRIBUTOR,
        created_by: user.id,
        display_name: "Kev",
        hide: true,
        ..
    })
    .await
    .unwrap();

    app.delete("/profile").with_cookies_from(&login).await.assert_redirect();

    let row = ContributorCreditOverride::query().first().await.unwrap().unwrap();
    assert!(row.hide);
    assert_eq!(row.display_name, None);
}
