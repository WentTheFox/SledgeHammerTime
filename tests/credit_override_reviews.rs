use app::models::{
    ApiToken, BOT_ENDPOINTS, CrowdinUser, DiscordUser, TranslationCreditOverride, TranslationCreditOverrideProposal,
    User,
};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::json;

struct Setup {
    proposal: TranslationCreditOverrideProposal,
    token: String,
}

/// A proposal from a translator, a bot token, and a reviewer whose Discord account is 900
async fn setup(reviewer_may_review: bool) -> Setup {
    let owner = User::factory().create().await.unwrap();
    create!(CrowdinUser {
        id: 7,
        username: "ada",
        full_name: "Ada L",
        avatar_url: None::<&str>,
        user_id: owner.id
    })
    .await
    .unwrap();

    let mut reviewer = User::factory().create().await.unwrap();
    update!(reviewer {
        horizon_access: reviewer_may_review
    })
    .await
    .unwrap();
    create!(DiscordUser {
        id: 900,
        name: "rev",
        discriminator: "0",
        display_name: None::<&str>,
        avatar: None::<&str>,
        user_id: reviewer.id
    })
    .await
    .unwrap();

    let proposal = create!(TranslationCreditOverrideProposal {
        crowdin_user_id: 7,
        language_code: "de",
        proposed_by: owner.id,
        display_name: "Countess Ada",
        avatar_url: None::<&str>,
        url: None::<&str>,
        ..
    })
    .await
    .unwrap();

    let console = User::factory().create().await.unwrap();
    let created = create!(ApiToken {
        user_id: console.id,
        name: "Bot token",
        token_hash: ApiToken::hash("secret"),
        abilities: json!([BOT_ENDPOINTS]),
    })
    .await
    .unwrap();

    Setup {
        proposal,
        token: format!("{}|secret", created.id),
    }
}

fn review_path(setup: &Setup) -> String {
    format!("/api/credit-overrides/{}/review", setup.proposal.id)
}

#[laravel::test]
async fn an_approved_proposal_becomes_the_override(app: Application) {
    let setup = setup(true).await;

    app.post(review_path(&setup))
        .header("authorization", format!("Bearer {}", setup.token))
        .json(json!({ "decision": "approve", "approver": { "id": 900 } }))
        .await
        .assert_ok()
        .assert_json_path("success", true);

    let row = TranslationCreditOverride::query().first().await.unwrap().unwrap();
    assert_eq!(row.display_name.as_deref(), Some("Countess Ada"));
    assert!(row.approved_by.is_some());
    assert_eq!(TranslationCreditOverrideProposal::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn a_rejected_proposal_stays_marked_as_rejected(app: Application) {
    let setup = setup(true).await;

    app.post(review_path(&setup))
        .header("authorization", format!("Bearer {}", setup.token))
        .json(json!({ "decision": "reject", "approver": { "id": 900 } }))
        .await
        .assert_ok();

    let proposal = TranslationCreditOverrideProposal::query()
        .first()
        .await
        .unwrap()
        .unwrap();
    assert!(proposal.rejected_at.is_some());
    assert_eq!(TranslationCreditOverride::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn only_reviewers_may_decide(app: Application) {
    let setup = setup(false).await;

    app.post(review_path(&setup))
        .header("authorization", format!("Bearer {}", setup.token))
        .json(json!({ "decision": "approve", "approver": { "id": 900 } }))
        .await
        .assert_ok()
        .assert_json_path("success", false);

    assert_eq!(TranslationCreditOverride::query().count().await.unwrap(), 0);
    assert_eq!(TranslationCreditOverrideProposal::query().count().await.unwrap(), 1);
}

#[laravel::test]
async fn requests_without_a_valid_bot_token_are_refused(app: Application) {
    let setup = setup(true).await;
    let body = json!({ "decision": "approve", "approver": { "id": 900 } });

    app.post(review_path(&setup))
        .json(body.clone())
        .await
        .assert_status(401);
    app.post(review_path(&setup))
        .header("authorization", format!("Bearer {}", "1|wrong"))
        .json(body)
        .await
        .assert_status(401);
}
