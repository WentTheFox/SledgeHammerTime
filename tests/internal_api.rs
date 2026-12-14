use app::models::{ApiToken, BotCommand, DiscordUser, TelemetryCommandExecution, User};
use laravel::auth::social::{self, Provider};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

fn configured() -> Application {
    app::testing::configure()
        .with_env("INTERNAL_API_SECRET", "shh")
        .create()
}

const SERVICE: &str = "Bearer shh";

fn discord_login() -> social::SocialFake {
    social::fake().with(
        Provider::new("discord"),
        social::User::fake("111").raw(json!({ "username": "fox", "discriminator": "0" })),
    )
}

/// A key made through the page, returned as the person would paste it
async fn user_key(app: &Application, scopes: serde_json::Value) -> String {
    let login = app.get("/oauth/callback/discord").await;
    app.post("/api-keys")
        .json(json!({ "name": "CI", "discord_user_id": 111, "scopes": scopes }))
        .with_cookies_from(&login)
        .await
        .assert_redirect();
    let key = ApiToken::query().first().await.unwrap().unwrap();
    // The page showed the secret once, so a test sets its own
    let mut key = key;
    let token_hash = ApiToken::hash("htk_secret");
    laravel::model::update!(key { token_hash }).await.unwrap();

    format!("{}|htk_secret", key.id)
}

#[laravel::test(app = configured)]
async fn the_shared_secret_is_required(app: Application) {
    app.post("/internal/keys/validate")
        .json(json!({ "token": "1|x" }))
        .await
        .assert_status(403);
    app.post("/internal/keys/validate")
        .header("authorization", "Bearer wrong")
        .json(json!({ "token": "1|x" }))
        .await
        .assert_status(403);
}

#[laravel::test]
async fn without_a_secret_configured_nothing_is_served(app: Application) {
    app.post("/internal/keys/validate")
        .header("authorization", SERVICE)
        .json(json!({ "token": "1|x" }))
        .await
        .assert_status(500);
}

#[laravel::test(app = configured)]
async fn a_key_is_described_to_the_api_server(app: Application) {
    let _social = discord_login();
    let token = user_key(&app, json!(["settings:read", "timestamps:create"])).await;
    let owner = User::query().first().await.unwrap().unwrap();

    app.post("/internal/keys/validate")
        .header("authorization", SERVICE)
        .json(json!({ "token": token }))
        .await
        .assert_ok()
        .assert_json_path("kind", "user")
        .assert_json_path("discord_user_id", 111)
        .assert_json_path("user_id", owner.id.to_string())
        .assert_json_path("scopes.0", "timestamps:create")
        .assert_json_path("scopes.1", "settings:read");
    assert!(ApiToken::query().first().await.unwrap().unwrap().last_used_at.is_some());

    for bad in ["nope", "1|wrong", "999|htk_secret"] {
        app.post("/internal/keys/validate")
            .header("authorization", SERVICE)
            .json(json!({ "token": bad }))
            .await
            .assert_status(401);
    }
}

#[laravel::test(app = configured)]
async fn expired_keys_and_keys_of_unlinked_accounts_are_refused(app: Application) {
    let _social = discord_login();
    let token = user_key(&app, json!(["settings:read"])).await;
    let validate = || {
        app.post("/internal/keys/validate")
            .header("authorization", SERVICE)
            .json(json!({ "token": token.clone() }))
    };
    validate().await.assert_ok();

    let mut account = DiscordUser::first_where(DiscordUser::id.eq(111))
        .await
        .unwrap()
        .unwrap();
    laravel::model::update!(account { user_id: None::<i64> }).await.unwrap();
    validate().await.assert_status(401);

    let mut key = ApiToken::query().first().await.unwrap().unwrap();
    let expires_at = Some(laravel::now().timestamp() - 60.seconds());
    laravel::model::update!(key { expires_at }).await.unwrap();
    validate().await.assert_status(401);
}

#[laravel::test(app = configured)]
async fn only_the_console_user_has_a_service_key(app: Application) {
    let service = |owner: i64, secret: &'static str| async move {
        create!(ApiToken {
            user_id: owner,
            name: "Bot service key",
            token_hash: ApiToken::hash(secret),
            abilities: json!(["act-as-discord-user"]),
        })
        .await
        .unwrap()
    };
    let console = create!(User { name: "Console" }).await.unwrap();
    let someone = User::factory().create().await.unwrap();
    let console_key = service(console.id, "console").await;
    let other_key = service(someone.id, "someone").await;

    app.post("/internal/keys/validate")
        .header("authorization", SERVICE)
        .json(json!({ "token": format!("{}|console", console_key.id) }))
        .await
        .assert_ok()
        .assert_json_path("kind", "service")
        .assert_json_path("user_id", serde_json::Value::Null)
        .assert_json_path("scopes.0", "timestamps:create");
    app.post("/internal/keys/validate")
        .header("authorization", SERVICE)
        .json(json!({ "token": format!("{}|someone", other_key.id) }))
        .await
        .assert_status(401);
}

#[laravel::test(app = configured)]
async fn settings_are_read_and_patched(app: Application) {
    create!(DiscordUser {
        id: 222,
        name: "owl",
        discriminator: "0"
    })
    .await
    .unwrap();

    app.patch("/internal/settings/222")
        .header("authorization", SERVICE)
        .json(json!({ "timezone": "GMT+02:00", "ephemeral": false }))
        .await
        .assert_ok()
        .assert_json_path("timezone", "GMT+02:00")
        .assert_json_path("ephemeral", false);
    app.patch("/internal/settings/222")
        .header("authorization", SERVICE)
        .json(json!({ "header": false }))
        .await
        .assert_ok()
        .assert_json_path("timezone", "GMT+02:00")
        .assert_json_path("header", false);
    app.patch("/internal/settings/222")
        .header("authorization", SERVICE)
        .json(json!({ "timezone": null }))
        .await
        .assert_ok()
        .assert_json_path("timezone", "GMT");
    app.get("/internal/settings/222")
        .header("authorization", SERVICE)
        .await
        .assert_ok()
        .assert_json_path("header", false);

    app.patch("/internal/settings/222")
        .header("authorization", SERVICE)
        .json(json!({ "timezone": "Mars/Base" }))
        .await
        .assert_status(422);
    app.patch("/internal/settings/333")
        .header("authorization", SERVICE)
        .json(json!({ "header": true }))
        .await
        .assert_status(404);
}

#[laravel::test(app = configured)]
async fn runs_from_other_sources_are_counted_with_the_bots(app: Application) {
    create!(BotCommand {
        id: 42,
        name: "at",
        kind: 1,
        ..
    })
    .await
    .unwrap();

    for source in ["api", "mcp"] {
        app.post("/internal/command-telemetry")
            .header("authorization", SERVICE)
            .json(json!({ "commandName": "at", "locale": "en", "source": source }))
            .await
            .assert_ok();
    }
    app.post("/internal/command-telemetry")
        .header("authorization", SERVICE)
        .json(json!({ "commandName": "at", "locale": "en", "source": "api" }))
        .await
        .assert_ok()
        .assert_json_path("executionNumber", 3);
    assert_eq!(
        TelemetryCommandExecution::query()
            .filter(TelemetryCommandExecution::source.eq("api"))
            .count()
            .await
            .unwrap(),
        2
    );

    app.post("/internal/command-telemetry")
        .header("authorization", SERVICE)
        .json(json!({ "commandName": "nope", "locale": "en", "source": "api" }))
        .await
        .assert_status(404);
    app.post("/internal/command-telemetry")
        .header("authorization", SERVICE)
        .json(json!({ "commandName": "at", "locale": "en", "source": "carrier-pigeon" }))
        .await
        .assert_status(422);
}
