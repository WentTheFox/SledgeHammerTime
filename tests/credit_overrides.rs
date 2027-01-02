use app::models::{CrowdinUser, TranslationCreditOverride, TranslationCreditOverrideProposal, Translator, User};
use app::support::crowdin;
use laravel::auth::social::{self, Provider};
use laravel::http::client;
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
        .get("/en/profile")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia();

    page.equals("crowdinUsers.0.translators.0.languageCode", "de")
        .equals("crowdinUsers.0.translators.0.override.displayName", "Countess Ada");
}

async fn stored_hide() -> Vec<bool> {
    Translator::query()
        .filter(Translator::language_code.eq("de"))
        .get()
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.hide)
        .collect()
}

async fn credits_of_german() -> usize {
    crowdin::invalidate_cache().await.unwrap();

    crowdin::locale_data("de").await.unwrap()["credits"]
        .as_array()
        .unwrap()
        .len()
}

#[laravel::test]
async fn hiding_and_unhiding_is_stored_on_the_translator(app: Application) {
    let _social = discord_login();
    let (login, _) = translator(&app).await;

    app.put("/credit-overrides/7/de")
        .json(json!({ "hide": true }))
        .with_cookies_from(&login)
        .await
        .assert_redirect();
    assert_eq!(stored_hide().await, [true]);

    app.put("/credit-overrides/7/de")
        .json(json!({ "hide": false }))
        .with_cookies_from(&login)
        .await
        .assert_redirect();
    assert_eq!(stored_hide().await, [false]);

    app.put("/credit-overrides/7/de")
        .json(json!({ "hide": true }))
        .with_cookies_from(&login)
        .await
        .assert_redirect();
    app.delete("/credit-overrides/7/de")
        .with_cookies_from(&login)
        .await
        .assert_redirect();
    assert_eq!(stored_hide().await, [false]);
}

#[laravel::test]
async fn removing_an_override_that_does_not_hide_leaves_a_hidden_translator_hidden(app: Application) {
    let _social = discord_login();
    let (login, user) = translator(&app).await;
    crowdin::set_credit_hidden(7, "de", true).await.unwrap();
    create!(TranslationCreditOverride {
        crowdin_user_id: 7,
        language_code: "de",
        created_by: user.id,
        display_name: "Countess Ada",
        ..
    })
    .await
    .unwrap();

    app.delete("/credit-overrides/7/de")
        .with_cookies_from(&login)
        .await
        .assert_redirect();

    assert_eq!(stored_hide().await, [true]);
}

#[laravel::test]
async fn a_translator_who_deletes_their_account_stays_credited(app: Application) {
    let _social = discord_login();
    let (login, _) = translator(&app).await;

    app.delete("/profile").with_cookies_from(&login).await.assert_redirect();

    assert_eq!(User::query().count().await.unwrap(), 0);
    let account = CrowdinUser::find(7)
        .await
        .unwrap()
        .expect("the Crowdin account is kept");
    assert_eq!(account.user_id, None);
    assert!(account.access_token.is_none() && account.refresh_token.is_none());
    assert_eq!(credits_of_german().await, 1);
}

#[laravel::test]
async fn a_hidden_credit_stays_hidden_after_the_account_is_deleted(app: Application) {
    let _social = discord_login();
    let (login, _) = translator(&app).await;

    app.put("/credit-overrides/7/de")
        .json(json!({ "hide": true }))
        .with_cookies_from(&login)
        .await
        .assert_redirect();
    app.delete("/profile").with_cookies_from(&login).await.assert_redirect();

    assert_eq!(TranslationCreditOverride::query().count().await.unwrap(), 0);
    assert_eq!(stored_hide().await, [true]);
    assert_eq!(credits_of_german().await, 0);
}

#[laravel::test]
async fn a_crowdin_account_without_credits_goes_with_the_account(app: Application) {
    let _social = discord_login();
    let (login, _) = translator(&app).await;
    Translator::query().delete().await.unwrap();

    app.delete("/profile").with_cookies_from(&login).await.assert_redirect();

    assert!(CrowdinUser::find(7).await.unwrap().is_none());
}

#[laravel::test]
async fn the_import_keeps_a_hidden_translator_hidden(app: Application) {
    let _social = discord_login();
    translator(&app).await;
    crowdin::set_credit_hidden(7, "de", true).await.unwrap();
    let report = |language: &str| {
        json!({ "data": [{
            "user": { "id": 7, "username": "ada" },
            "translated": 9,
            "languages": [{ "id": language }],
        }] })
    };

    crowdin::persist_translators(&report("de"), 0, None).await.unwrap();
    assert_eq!(stored_hide().await, [true]);

    crowdin::persist_translators(&report("fr"), 0, None).await.unwrap();
    assert_eq!(
        stored_hide().await,
        [true],
        "missing from one report does not forget the choice"
    );

    crowdin::persist_translators(&report("de"), 5, None).await.unwrap();
    assert_eq!(
        stored_hide().await,
        [true, true],
        "another project's row of the language is hidden too"
    );
}

#[laravel::test]
async fn linking_the_crowdin_account_again_brings_back_the_hide_setting(app: Application) {
    let _social = discord_login();
    let (_, user) = translator(&app).await;
    crowdin::set_credit_hidden(7, "de", true).await.unwrap();

    crowdin::restore_hide_overrides(7, user.id).await.unwrap();
    crowdin::restore_hide_overrides(7, user.id).await.unwrap();

    let row = TranslationCreditOverride::query().first().await.unwrap().unwrap();
    assert!(row.hide);
    assert_eq!(row.created_by, user.id);
    assert_eq!(TranslationCreditOverride::query().count().await.unwrap(), 1);
}

fn with_review_webhook() -> Application {
    app::testing::configure()
        .with_envs([
            (
                "DISCORD_CREDITS_WEBHOOK_URL",
                "https://discord.com/api/webhooks/1/token",
            ),
            ("DISCORD_CREDITS_REVIEWER_ROLE_ID", "4242"),
        ])
        .create()
}

#[laravel::test(app = with_review_webhook)]
async fn a_proposed_name_cannot_ping_anyone_or_add_lines_to_the_announcement(app: Application) {
    let _social = discord_login();
    let (login, _) = translator(&app).await;
    let http = client::fake().with("discord.com/api/webhooks/1/token", json!({}));

    app.put("/credit-overrides/7/de")
        .json(json!({ "display_name": "@everyone [click](https://evil.example)\nURL: https://fine.example" }))
        .with_cookies_from(&login)
        .await
        .assert_redirect();

    http.assert_sent(|request| {
        let sent = request.data();
        let content = sent["components"][0]["components"][0]["content"]
            .as_str()
            .unwrap_or_default();

        sent["allowed_mentions"] == json!({ "parse": [], "roles": ["4242"] })
            && content.contains(r"Display name: @everyone \[click\]\(https://evil.example\) URL: https://fine.example")
    });
}

#[laravel::test]
async fn an_unapproved_suggestion_earns_no_credit_in_the_projects_own_languages(app: Application) {
    let _social = discord_login();
    translator(&app).await;
    for (language_code, approved) in [("en-GB", 0), ("hu", 1)] {
        create!(Translator {
            project_id: 0,
            crowdin_user_id: 7,
            language_code: language_code,
            translated: 3,
            approved: approved,
            voted: 0
        })
        .await
        .unwrap();
    }

    for (route, credited) in [("de", 1), ("en-GB", 0), ("hu", 1)] {
        let data = crowdin::locale_data(route).await.unwrap();
        assert_eq!(data["credits"].as_array().unwrap().len(), credited, "{route}");
    }
}
