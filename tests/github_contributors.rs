use app::support::github;
use laravel::http::client;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const URL: &str = "api.github.com/repos/WentTheFox/SledgeHammerTime/contributors*";

fn person(id: i64, login: &str, kind: &str, contributions: i64) -> Value {
    json!({ "id": id, "login": login, "type": kind, "contributions": contributions })
}

fn repository() -> Value {
    json!([
        person(81_610_442, "WentTheFox", "User", 6832),
        person(58_779_643, "crowdin-bot", "User", 27),
        person(49_699_333, "dependabot[bot]", "Bot", 25),
        person(210_107_275, "Jackappleteam", "User", 8),
        person(81_847, "claude", "User", 1),
        person(65_928_584, "thatkev", "User", 1),
        person(424_242, "newcomer", "User", 3),
    ])
}

async fn credited() -> Vec<String> {
    github::contributors()
        .await
        .iter()
        .map(|person| person["login"].as_str().unwrap().to_owned())
        .collect()
}

#[laravel::test]
async fn the_sync_credits_people_with_merged_commits(app: Application) {
    assert_eq!(credited().await, ["Jackappleteam", "thatkev"]);

    let _http = client::fake().with(URL, repository());
    app.command("github:refresh-users").await.assert_successful();

    assert_eq!(credited().await, ["Jackappleteam", "newcomer", "thatkev"]);
}

#[laravel::test]
async fn the_credits_stay_as_they_were_when_github_fails(app: Application) {
    let http = client::fake().with(URL, repository());
    app.command("github:refresh-users").await.assert_successful();
    drop(http);

    let http = client::fake().with(URL, 503);
    app.command("github:refresh-users").await.assert_failed();
    drop(http);
    let _http = client::fake().with(URL, json!([]));
    app.command("github:refresh-users").await.assert_successful();

    assert_eq!(credited().await, ["Jackappleteam", "newcomer", "thatkev"]);
}

fn with_opt_outs() -> Application {
    app::testing::configure()
        .with_env("GITHUB_CONTRIBUTORS_EXCLUDE", "ThatKev, 424242")
        .create()
}

#[laravel::test(app = with_opt_outs)]
async fn people_who_opted_out_are_left_out(app: Application) {
    assert_eq!(credited().await, ["Jackappleteam"]);

    let _http = client::fake().with(URL, repository());
    app.command("github:refresh-users").await.assert_successful();

    assert_eq!(credited().await, ["Jackappleteam"]);
}
