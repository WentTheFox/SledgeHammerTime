use app::models::{ApiToken, BotCommand, CrowdinUser, TranslationCreditOverride, User};
use app::support::env_file::write_value;
use laravel::cache;
use laravel::http::client;
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use serde_json::json;

fn bot_lists() -> Application {
    app::testing::configure()
        .with_envs([
            ("DISCORD_BOT_TOKEN", "discord-secret"),
            ("DISCORD_CLIENT_ID", "9001"),
            ("TOP_GG_TOKEN", "top-gg-secret"),
            ("DISCORD_BOT_LIST_TOKEN", "list-secret"),
            ("DISCORD_BOT_LIST_BOT_ID", "9002"),
        ])
        .create()
}

#[laravel::test(app = bot_lists)]
async fn the_server_count_goes_to_top_gg(app: Application) {
    let http = client::fake()
        .with(
            "discord.com/api/v10/applications/@me",
            json!({ "approximate_guild_count": 42 }),
        )
        .with("top.gg/api/bots/9001/stats", json!({}));

    app.command("botlists:update-top-gg-stats").await.assert_successful();

    http.assert_sent(|request| {
        request.url().ends_with("/bots/9001/stats")
            && request.has_header("authorization", "top-gg-secret")
            && request.data()["server_count"] == 42
    });
}

#[laravel::test(app = bot_lists)]
async fn the_server_count_goes_to_discord_bot_list(app: Application) {
    let http = client::fake()
        .with(
            "discord.com/api/v10/applications/@me",
            json!({ "approximate_guild_count": 7 }),
        )
        .with("discordbotlist.com/api/v1/bots/9002/stats", json!({}));

    app.command("botlists:update-discord-bot-list-stats")
        .await
        .assert_successful();

    http.assert_sent(|request| request.has_header("authorization", "list-secret") && request.data()["guilds"] == 7);
}

#[laravel::test(app = bot_lists)]
async fn a_rejected_report_fails_the_command(app: Application) {
    let _http = client::fake()
        .with(
            "discord.com/api/v10/applications/@me",
            json!({ "approximate_guild_count": 7 }),
        )
        .with("top.gg/api/*", 401);

    app.command("botlists:update-top-gg-stats").await.assert_failed();
}

#[laravel::test(app = bot_lists)]
async fn the_commands_go_to_discord_bot_list_without_the_removed_ones(app: Application) {
    create!(BotCommand {
        id: 1,
        name: "at",
        description: "Pick a time",
        kind: 1
    })
    .await
    .unwrap();
    create!(BotCommand {
        id: 2,
        name: "old",
        description: "Gone",
        kind: 1,
        deleted_at: laravel::now().timestamp()
    })
    .await
    .unwrap();
    let http = client::fake().with("discordbotlist.com/api/v1/bots/9002/commands", json!({}));

    app.command("botlists:update-discord-bot-list-commands")
        .await
        .assert_successful();

    http.assert_sent(|request| {
        let sent = request.data();
        sent.as_array().is_some_and(|commands| commands.len() == 1) && sent[0]["name"] == "at"
    });
}

#[laravel::test]
async fn without_tokens_nothing_is_reported(app: Application) {
    let http = client::fake();

    app.command("botlists:update-top-gg-stats").await.assert_failed();
    app.command("botlists:update-discord-bot-list-stats")
        .await
        .assert_failed();
    app.command("botlists:update-discord-bot-list-commands")
        .await
        .assert_failed();

    http.assert_nothing_sent();
}

#[laravel::test]
async fn clearing_the_page_cache_forgets_every_language_and_theme(app: Application) {
    let key = "page-html-dev-home-en-system-v0";
    let other = "page-html-dev-legal-de-dark-v0";
    for key in [key, other, "unrelated"] {
        cache::put(key, json!("page"), 1.hour()).await.unwrap();
    }

    app.command("page-cache:clear").await.assert_successful();

    assert!(cache::get::<serde_json::Value>(key).await.unwrap().is_none());
    assert!(cache::get::<serde_json::Value>(other).await.unwrap().is_none());
    assert!(cache::get::<serde_json::Value>("unrelated").await.unwrap().is_some());
}

fn bot_with_webhooks() -> Application {
    app::testing::configure()
        .with_env("DISCORD_BOT_TOKEN", "discord-secret")
        .create()
}

#[laravel::test(app = bot_with_webhooks)]
async fn a_webhook_is_registered_and_saved_to_the_env_file(app: Application) {
    let env = std::env::temp_dir().join(format!("env-{}", std::process::id()));
    std::fs::write(&env, "A=1\nDISCORD_CREDITS_WEBHOOK_URL=old\nB=2\n").unwrap();
    let http = client::fake().with(
        "discord.com/api/v10/channels/55/webhooks",
        json!({ "id": "11", "token": "abc" }),
    );

    app.command(&format!(
        "discord:register-credits-webhook 55 --env-file {}",
        env.display()
    ))
    .await
    .assert_successful();

    http.assert_sent(|request| request.has_header("authorization", "Bot discord-secret"));
    assert_eq!(
        std::fs::read_to_string(&env).unwrap(),
        "A=1\nDISCORD_CREDITS_WEBHOOK_URL=https://discord.com/api/webhooks/11/abc\nB=2\n"
    );
}

#[test]
fn a_missing_env_value_is_appended() {
    let env = std::env::temp_dir().join(format!("env-append-{}", std::process::id()));
    std::fs::write(&env, "A=1").unwrap();

    write_value(&env, "B", "2").unwrap();

    assert_eq!(std::fs::read_to_string(&env).unwrap(), "A=1\nB=2\n");
}

#[laravel::test]
async fn credit_overrides_are_imported_from_the_language_config(app: Application) {
    for id in [7, 8] {
        create!(CrowdinUser {
            id,
            username: "ada",
            full_name: None::<&str>,
            avatar_url: None::<&str>,
            user_id: None::<laravel::str::Uuid>
        })
        .await
        .unwrap();
    }
    let file = std::env::temp_dir().join(format!("config-{}.json", std::process::id()));
    std::fs::write(
        &file,
        json!({ "languages": {
            "de": { "crowdinLocale": "de", "creditOverrides": {
                "7": { "displayName": "Ada", "url": "https://example.com" },
                "8": null,
                "999": { "displayName": "Nobody" }
            } }
        } })
        .to_string(),
    )
    .unwrap();

    app.command(&format!("crowdin:import-overrides --path {}", file.display()))
        .await
        .assert_successful();

    let ada = TranslationCreditOverride::first_where(TranslationCreditOverride::crowdin_user_id.eq(7))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(ada.display_name.as_deref(), Some("Ada"));
    assert_eq!(ada.language_code, "de");
    assert!(!ada.hide && ada.approved_at.is_some());
    let hidden = TranslationCreditOverride::first_where(TranslationCreditOverride::crowdin_user_id.eq(8))
        .await
        .unwrap()
        .unwrap();
    assert!(hidden.hide);
    assert_eq!(TranslationCreditOverride::query().count().await.unwrap(), 2);
    assert_eq!(User::query().filter(User::name.eq("Console")).count().await.unwrap(), 1);
}

#[laravel::test]
async fn expired_api_keys_are_pruned_after_the_retention_period(app: Application) {
    let user = User::factory().create().await.unwrap();
    let key = async |name: &'static str, expires_in: Option<i64>| {
        create!(ApiToken {
            tokenable_type: app::models::USER_TYPE,
            tokenable_id: user.id,
            name: name,
            token: ApiToken::hash(name),
            abilities: Some(ApiToken::encode_abilities(&["settings:read"])),
            expires_at: expires_in.map(|hours| laravel::now().timestamp() + (hours * 3600).seconds()),
        })
        .await
        .unwrap()
    };
    key("working", None).await;
    key("recently expired", Some(-24 * 30 + 1)).await;
    key("long expired", Some(-24 * 30 - 1)).await;

    app.command("api-keys:prune-expired").await.assert_successful();

    let mut names: Vec<String> = ApiToken::query()
        .get()
        .await
        .unwrap()
        .into_iter()
        .map(|key| key.name)
        .collect();
    names.sort();
    assert_eq!(names, ["recently expired", "working"]);
}

fn with_a_crowdin_project() -> Application {
    app::testing::configure()
        .with_env("CROWDIN_PROJECT_ID", "750053")
        .create()
}

#[laravel::test(app = with_a_crowdin_project)]
async fn the_translator_report_is_requested_with_a_date_crowdin_accepts(app: Application) {
    let http = client::fake().with("api.crowdin.com/api/v2/projects/750053/reports", 400);

    app.command("crowdin:fetch-translators").await.assert_failed();

    http.assert_sent(|request| {
        let date = request.data()["schema"]["dateTo"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let shape: String = date.chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect();

        shape == "0000-00-00T00:00:00+00:00"
    });
}
