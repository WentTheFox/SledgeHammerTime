use app::models::{
    ApiToken, BOT_ENDPOINTS, BotCommand, BotCommandOption, TelemetryCommandExecution, TelemetryUsage, User,
};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

async fn bot_token() -> String {
    let console = User::factory().create().await.unwrap();
    let token = create!(ApiToken {
        user_id: console.id,
        name: "Bot token",
        token_hash: ApiToken::hash("secret"),
        abilities: json!([BOT_ENDPOINTS]),
    })
    .await
    .unwrap();

    format!("Bearer {}|secret", token.id)
}

#[laravel::test]
async fn a_command_run_is_recorded_and_numbered(app: Application) {
    let authorization = bot_token().await;
    let command = create!(BotCommand {
        id: 42,
        name: "at",
        kind: 1,
        ..
    })
    .await
    .unwrap();
    create!(BotCommandOption {
        bot_command_id: command.id,
        name: "hour",
        kind: 4,
        ..
    })
    .await
    .unwrap();
    let body = json!({ "locale": "de", "commandId": 42, "options": [{ "name": "hour" }, { "name": "unknown" }] });

    for _ in 0..2 {
        app.post("/api/command-telemetry")
            .header("authorization", authorization.clone())
            .json(body.clone())
            .await
            .assert_ok();
    }

    app.post("/api/command-telemetry")
        .header("authorization", authorization)
        .json(body)
        .await
        .assert_ok()
        .assert_json_path("executionNumber", 3)
        .assert_json_path("commandName", "at")
        .assert_json_path("commandId", "42");
    assert_eq!(TelemetryCommandExecution::query().count().await.unwrap(), 3);
}

#[laravel::test]
async fn the_privacy_policy_link_follows_the_language(app: Application) {
    let authorization = bot_token().await;
    create!(BotCommand {
        id: 42,
        name: "at",
        kind: 1,
        ..
    })
    .await
    .unwrap();

    let response = app
        .post("/api/command-telemetry")
        .header("authorization", authorization)
        .json(json!({ "locale": "pt_BR", "commandId": 42 }))
        .await;
    let url = response.assert_ok().json()["privacyPolicyUrl"]
        .as_str()
        .unwrap()
        .to_owned();

    assert!(url.ends_with("/pt-BR/legal#telemetry-statistics"), "{url}");
}

#[laravel::test]
async fn unknown_commands_are_not_recorded(app: Application) {
    let authorization = bot_token().await;

    app.post("/api/command-telemetry")
        .header("authorization", authorization)
        .json(json!({ "locale": "en", "commandId": 1 }))
        .await
        .assert_status(404);
    assert_eq!(TelemetryCommandExecution::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn telemetry_needs_the_bots_token(app: Application) {
    app.post("/api/command-telemetry")
        .json(json!({ "locale": "en", "commandId": 1 }))
        .await
        .assert_status(401);
}

#[laravel::test]
async fn the_usage_is_rebuilt_from_the_raw_rows(app: Application) {
    let authorization = bot_token().await;
    let command = create!(BotCommand {
        id: 42,
        name: "at",
        kind: 1,
        ..
    })
    .await
    .unwrap();
    let option = create!(BotCommandOption {
        bot_command_id: command.id,
        name: "hour",
        kind: 4,
        ..
    })
    .await
    .unwrap();
    let body = json!({ "locale": "en", "commandId": 42, "options": [{ "name": "hour" }] });
    for _ in 0..2 {
        app.post("/api/command-telemetry")
            .header("authorization", authorization.clone())
            .json(body.clone())
            .await
            .assert_ok();
    }
    create!(TelemetryUsage {
        source_type: "command",
        source_id: "42",
        date: laravel::time::civil::date(2020, 1, 1),
        value: 99,
        ..
    })
    .await
    .unwrap();

    app.command("telemetry:calculate-usage").await.assert_successful();

    let usage = TelemetryUsage::query().get().await.unwrap();
    assert_eq!(usage.len(), 2, "the stale row goes");
    let for_command = usage.iter().find(|usage| usage.source_type == "command").unwrap();
    assert_eq!((for_command.source_id.as_str(), for_command.value), ("42", 2));
    let for_option = usage.iter().find(|usage| usage.source_type == "option").unwrap();
    assert_eq!(for_option.source_id, option.id.to_string());
    assert_eq!(for_option.source, "discord-bot");

    let command = BotCommand::find(42).await.unwrap().unwrap();
    assert_eq!(command.total_executions, Some(2));
    let option = BotCommandOption::find(option.id).await.unwrap().unwrap();
    assert_eq!(option.total_uses, Some(2));
}
