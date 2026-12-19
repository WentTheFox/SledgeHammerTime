use laravel::cache;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use serde_json::json;

fn app_with_page_cache() -> Application {
    app::testing::configure()
        .with_envs([("APP_PAGE_CACHE_ENABLED", "true"), ("GIT_COMMIT_HASH", "test")])
        .create()
}

#[laravel::test]
async fn saved_settings_come_back(app: Application) {
    app.get("/frontend/local-settings")
        .await
        .assert_ok()
        .assert_json(json!({}));

    let saved = app
        .post("/frontend/local-settings")
        .json(json!({ "flat-ui": "true", "hour-cycle": "h24" }))
        .await;
    saved.assert_ok();

    app.get("/frontend/local-settings")
        .with_cookies_from(&saved)
        .await
        .assert_ok()
        .assert_json(json!({ "flat-ui": "true", "hour-cycle": "h24" }));
}

#[laravel::test]
async fn new_settings_are_added_to_the_saved_ones_and_null_forgets(app: Application) {
    let first = app
        .post("/frontend/local-settings")
        .json(json!({ "flat-ui": "true", "nlp-input": "false" }))
        .await;
    let second = app
        .post("/frontend/local-settings")
        .json(json!({ "hour-cycle": "h12", "nlp-input": null }))
        .with_cookies_from(&first)
        .await;
    second.assert_ok();

    app.get("/frontend/local-settings")
        .with_cookies_from(&second)
        .await
        .assert_json(json!({ "flat-ui": "true", "hour-cycle": "h12" }));
}

#[laravel::test]
async fn invalid_values_are_refused_and_unknown_settings_ignored(app: Application) {
    app.post("/frontend/local-settings")
        .json(json!({ "hour-cycle": "h13" }))
        .header("accept", "application/json")
        .await
        .assert_status(422);

    let saved = app
        .post("/frontend/local-settings")
        .json(json!({ "flat-ui": "true", "something-else": "1" }))
        .await;
    saved.assert_ok();

    app.get("/frontend/local-settings")
        .with_cookies_from(&saved)
        .await
        .assert_json(json!({ "flat-ui": "true" }));
}

#[laravel::test]
async fn the_chosen_theme_is_rendered_on_the_page(app: Application) {
    let saved = app
        .post("/frontend/local-settings")
        .json(json!({ "light-theme": "true" }))
        .await;

    app.get("/en")
        .with_cookies_from(&saved)
        .await
        .assert_ok()
        .assert_see("data-theme=\"light\"");
    app.get("/en").await.assert_ok().assert_dont_see("data-theme=");
}

#[laravel::test(app = app_with_page_cache)]
async fn each_theme_has_its_own_cached_page(app: Application) {
    let page = |text: &str| {
        format!(
            r#"<!DOCTYPE html><html><body><script data-page="app" type="application/json">{{"component":"Picker","props":{{"status":null,"errors":{{}}}}}}</script><div data-server-rendered="true" id="app">{text}</div></body></html>"#
        )
    };
    for (theme, text) in [("system", "for the system"), ("dark", "for dark")] {
        cache::put(
            &format!("page-html-test-home-en-{theme}-v0"),
            json!({ "html": page(text), "last_modified": 1_796_000_000 }),
            1.hour(),
        )
        .await
        .unwrap();
    }
    let dark = app
        .post("/frontend/local-settings")
        .json(json!({ "light-theme": "false" }))
        .await;

    app.get("/en").await.assert_see("for the system");
    app.get("/en").with_cookies_from(&dark).await.assert_see("for dark");
}
