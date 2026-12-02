use app::models::{CrowdinUser, TranslationCreditOverride, TranslationCreditOverrideProposal, Translator, User};
use app::support::crowdin;
use laravel::auth::social::{self, Provider};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

fn discord_login() -> social::SocialFake {
    social::fake().with(
        Provider::new("discord"),
        social::User::fake("111").raw(json!({ "username": "fox", "discriminator": "0" })),
    )
}

/// A logged-in person with a linked Crowdin account (id 7) that translated German
async fn translator(app: &Application) -> (TestResponse, User) {
    let login = app.get("/oauth/callback/discord").await;
    let user = User::query().first().await.unwrap().unwrap();

    create!(CrowdinUser {
        id: 7,
        username: "ada",
        full_name: "Ada L",
        avatar_url: None::<&str>,
        user_id: user.id
    })
    .await
    .unwrap();
    create!(Translator {
        project_id: 0,
        crowdin_user_id: 7,
        language_code: "de",
        translated: 3,
        approved: 0,
        voted: 0
    })
    .await
    .unwrap();

    (login, user)
}

#[laravel::test]
async fn hiding_a_language_removes_the_translator_from_its_credits(app: Application) {
    let _social = discord_login();
    let (login, _) = translator(&app).await;

    assert_eq!(
        crowdin::locale_data("de").await.unwrap()["credits"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    app.put("/credit-overrides/7/de")
        .json(json!({ "hide": true }))
        .with_cookies_from(&login)
        .await
        .assert_redirect();

    assert_eq!(
        crowdin::locale_data("de").await.unwrap()["credits"]
            .as_array()
            .unwrap()
            .len(),
        0
    );

    app.put("/credit-overrides/7/de")
        .json(json!({ "hide": false }))
        .with_cookies_from(&login)
        .await
        .assert_redirect();

    assert_eq!(
        TranslationCreditOverride::query().count().await.unwrap(),
        0,
        "a blank override is not kept"
    );
    assert_eq!(
        crowdin::locale_data("de").await.unwrap()["credits"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[laravel::test]
async fn a_new_name_waits_for_review_and_only_one_can_wait(app: Application) {
    let _social = discord_login();
    let (login, _) = translator(&app).await;

    app.put("/credit-overrides/7/de")
        .json(json!({ "display_name": "Countess Ada" }))
        .with_cookies_from(&login)
        .await
        .assert_redirect();

    assert_eq!(TranslationCreditOverride::query().count().await.unwrap(), 0);
    assert_eq!(TranslationCreditOverrideProposal::query().count().await.unwrap(), 1);
    assert_eq!(
        crowdin::locale_data("de").await.unwrap()["credits"][0]["displayName"],
        "Ada L"
    );

    app.put("/credit-overrides/7/de")
        .json(json!({ "display_name": "Another" }))
        .header("accept", "application/json")
        .with_cookies_from(&login)
        .await
        .assert_status(422);

    app.delete("/credit-overrides/7/de/proposal")
        .with_cookies_from(&login)
        .await
        .assert_redirect();
    assert_eq!(TranslationCreditOverrideProposal::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn an_approved_override_changes_the_credits_and_taking_it_away_needs_no_review(app: Application) {
    let _social = discord_login();
    let (login, user) = translator(&app).await;

    create!(TranslationCreditOverride {
        crowdin_user_id: 7,
        language_code: "de",
        created_by: user.id,
        display_name: "Countess Ada",
        url: "https://example.com/ada",
        ..
    })
    .await
    .unwrap();

    let credit = &crowdin::locale_data("de").await.unwrap()["credits"][0];
    assert_eq!(credit["displayName"], "Countess Ada");
    assert_eq!(credit["url"], "https://example.com/ada");

    app.put("/credit-overrides/7/de")
        .json(json!({ "display_name": "Countess Ada" }))
        .with_cookies_from(&login)
        .await
        .assert_redirect();

    assert_eq!(TranslationCreditOverrideProposal::query().count().await.unwrap(), 0);
    let row = TranslationCreditOverride::query().first().await.unwrap().unwrap();
    assert_eq!(row.url, None);
    assert_eq!(
        crowdin::locale_data("de").await.unwrap()["credits"][0]["url"],
        "https://crowdin.com/profile/ada"
    );
}

#[laravel::test]
async fn nobody_edits_the_credits_of_another_persons_account(app: Application) {
    let _social = discord_login();
    let (_, _) = translator(&app).await;

    let _other = social::fake().with(
        Provider::new("discord"),
        social::User::fake("222").raw(json!({ "username": "kit", "discriminator": "0" })),
    );
    let other = app.get("/oauth/callback/discord").await;

    app.put("/credit-overrides/7/de")
        .json(json!({ "hide": true }))
        .with_cookies_from(&other)
        .await
        .assert_status(403);
    assert_eq!(TranslationCreditOverride::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn an_override_can_be_copied_to_another_language(app: Application) {
    let _social = discord_login();
    let (login, user) = translator(&app).await;

    create!(TranslationCreditOverride {
        crowdin_user_id: 7,
        language_code: "de",
        created_by: user.id,
        display_name: "Countess Ada",
        ..
    })
    .await
    .unwrap();

    app.put("/credit-overrides/7/fr/copy")
        .json(json!({ "source_language": "de" }))
        .with_cookies_from(&login)
        .await
        .assert_redirect();

    assert_eq!(TranslationCreditOverride::query().count().await.unwrap(), 2);

    app.put("/credit-overrides/7/it/copy")
        .json(json!({ "source_language": "xx" }))
        .header("accept", "application/json")
        .with_cookies_from(&login)
        .await
        .assert_status(422);
}

#[laravel::test]
async fn the_profile_lists_the_translators_with_their_credit(app: Application) {
    let _social = discord_login();
    let (login, user) = translator(&app).await;

    create!(TranslationCreditOverride {
        crowdin_user_id: 7,
        language_code: "de",
        created_by: user.id,
        display_name: "Countess Ada",
        ..
    })
    .await
    .unwrap();

    let page = app
        .get("/profile")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia();

    page.equals("crowdinUsers.0.translators.0.languageCode", "de")
        .equals("crowdinUsers.0.translators.0.override.displayName", "Countess Ada");
}
