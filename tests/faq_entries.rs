use app::models::{ApiToken, BOT_ENDPOINTS, FaqEntry, User};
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
async fn the_bot_replaces_the_questions_with_converted_answers(app: Application) {
    FaqEntry::factory().create().await.unwrap();
    let authorization = bot_token().await;

    app.put("/api/faq-entries")
        .header("authorization", authorization)
        .json(json!({
            "guild_id": "555",
            "entries": [
                { "identifier": 2, "topic": "Later", "source_text": "**bold** and <#9>" },
                { "identifier": 1, "topic": "First", "source_text": "<script>x</script>" },
            ],
            "channels": [{ "id": "9", "name": "general" }],
        }))
        .await
        .assert_ok()
        .assert_json_path("count", 2);

    let entries = FaqEntry::query()
        .order_by(FaqEntry::identifier.asc())
        .get()
        .await
        .unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].converted_html, "&lt;script&gt;x&lt;/script&gt;");
    assert!(
        entries[1]
            .converted_html
            .starts_with("<strong>bold</strong> and <a href=\"https://discord.com/channels/555/9\"")
    );
}

#[laravel::test]
async fn questions_are_validated_before_anything_is_replaced(app: Application) {
    FaqEntry::factory().create().await.unwrap();
    let authorization = bot_token().await;

    app.put("/api/faq-entries")
        .header("authorization", authorization)
        .json(json!({ "guild_id": "555", "entries": [{ "identifier": 10000, "topic": "", "source_text": "x" }] }))
        .await
        .assert_status(422);

    assert_eq!(FaqEntry::query().count().await.unwrap(), 1);
}

#[laravel::test]
async fn only_the_bot_may_replace_the_questions(app: Application) {
    app.put("/api/faq-entries")
        .json(json!({ "guild_id": "555", "entries": [] }))
        .await
        .assert_status(401);
}
