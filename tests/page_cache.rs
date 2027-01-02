use app::http::middleware::{is_complete_page, is_rendered_by, is_shared_page};
use app::models::User;
use laravel::cache;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const EN_KEY: &str = "page-html-test-home-en-system-v0";
const PAGE: &str = r#"<!DOCTYPE html><html><body><script data-page="app" type="application/json">{"component":"Picker","props":{"status":null,"errors":{}}}</script><div data-server-rendered="true" id="app">rendered earlier</div></body></html>"#;

fn app_with_page_cache() -> Application {
    app::testing::configure()
        .with_envs([("APP_PAGE_CACHE_ENABLED", "true"), ("GIT_COMMIT_HASH", "test")])
        .create()
}

fn app_with_cache_left_off() -> Application {
    app::testing::configure().with_env("GIT_COMMIT_HASH", "test").create()
}

async fn store(key: &str, html: &str, last_modified: i64) {
    cache::put(key, json!({ "html": html, "last_modified": last_modified }), 1.hour())
        .await
        .unwrap();
}

#[laravel::test(app = app_with_page_cache)]
async fn a_cached_page_is_served_with_its_validators(app: Application) {
    store(EN_KEY, PAGE, 1_796_000_000).await;

    app.get("/en")
        .await
        .assert_ok()
        .assert_see("rendered earlier")
        .assert_header("cache-control", "public, max-age=0, must-revalidate")
        .assert_header("last-modified", "Mon, 30 Nov 2026 00:53:20 GMT");
}

#[laravel::test(app = app_with_page_cache)]
async fn a_browser_with_the_current_copy_gets_not_modified(app: Application) {
    store(EN_KEY, PAGE, 1_796_000_000).await;

    app.get("/en")
        .header("if-modified-since", "Mon, 30 Nov 2026 00:53:20 GMT")
        .await
        .assert_status(304);
    app.get("/en")
        .header("if-modified-since", "Sun, 29 Nov 2026 00:00:00 GMT")
        .await
        .assert_ok()
        .assert_see("rendered earlier");
}

#[laravel::test(app = app_with_page_cache)]
async fn every_language_has_its_own_page(app: Application) {
    store(EN_KEY, PAGE, 1_796_000_000).await;

    app.get("/pt-BR").await.assert_ok().assert_dont_see("rendered earlier");
}

#[laravel::test(app = app_with_page_cache)]
async fn inertia_visits_are_never_served_from_the_cache(app: Application) {
    store(EN_KEY, PAGE, 1_796_000_000).await;

    app.get("/en")
        .header("x-inertia", "true")
        .await
        .assert_dont_see("rendered earlier")
        .assert_header_missing("last-modified");
}

#[laravel::test(app = app_with_page_cache)]
async fn a_visit_with_a_query_is_served_the_cached_plain_page(app: Application) {
    store(EN_KEY, PAGE, 1_796_000_000).await;

    app.get("/en?t=1700000000")
        .await
        .assert_ok()
        .assert_see("rendered earlier")
        .assert_header("cache-control", "public, max-age=0, must-revalidate")
        .assert_header("last-modified", "Mon, 30 Nov 2026 00:53:20 GMT");
    app.get("/en?tz=Asia%2FShanghai").await.assert_see("rendered earlier");
    app.get("/en?t=1700000000&tz=GMT%2000:00")
        .await
        .assert_see("rendered earlier");
}

#[laravel::test(app = app_with_page_cache)]
async fn a_visit_with_a_query_is_never_stored(app: Application) {
    app.get("/en?t=1700000000")
        .await
        .assert_ok()
        .assert_header_missing("last-modified");
    app.get("/en/legal?amp=1")
        .await
        .assert_status(302)
        .assert_header_missing("last-modified");

    assert!(cache::get::<Value>(EN_KEY).await.unwrap().is_none());
    assert!(
        cache::get::<Value>("page-html-test-legal-en-system-v0")
            .await
            .unwrap()
            .is_none()
    );
}

#[laravel::test(app = app_with_page_cache)]
async fn every_static_public_page_has_its_own_cache_entry(app: Application) {
    for (page, path) in [
        ("botInfo", "/en/app"),
        ("legal", "/en/legal"),
        ("analytics", "/en/analytics"),
    ] {
        let key = format!("page-html-test-{page}-en-system-v0");
        store(&key, PAGE, 1_796_000_000).await;
        app.get(path)
            .await
            .assert_ok()
            .assert_see("rendered earlier")
            .assert_header("last-modified", "Mon, 30 Nov 2026 00:53:20 GMT");
    }
}

#[laravel::test(app = app_with_page_cache)]
async fn a_static_page_leaves_out_the_visitor_and_language_credits(app: Application) {
    let user = User::factory().create().await.unwrap();

    for path in ["/en", "/en/app", "/en/legal", "/en/analytics"] {
        app.get(path)
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("auth.user", Value::Null)
            .equals("crowdinData", Value::Null);
    }
}

#[laravel::test(app = app_with_page_cache)]
async fn a_page_the_ssr_server_did_not_render_is_not_stored(app: Application) {
    app.get("/en").await.assert_ok().assert_header_missing("last-modified");

    assert!(cache::get::<Value>(EN_KEY).await.unwrap().is_none());
}

#[laravel::test(app = app_with_page_cache)]
async fn an_incomplete_cached_page_is_dropped_and_rendered_again(app: Application) {
    store(EN_KEY, "<!DOCTYPE html><html><body>cut short", 1_796_000_000).await;

    app.get("/en").await.assert_ok().assert_dont_see("cut short");

    assert!(cache::get::<Value>(EN_KEY).await.unwrap().is_none());
}

#[laravel::test(app = app_with_cache_left_off)]
async fn nothing_is_cached_unless_it_is_switched_on(app: Application) {
    store(EN_KEY, PAGE, 1_796_000_000).await;

    app.get("/en")
        .await
        .assert_ok()
        .assert_dont_see("rendered earlier")
        .assert_header_missing("last-modified");
}

#[test]
fn only_a_whole_server_rendered_document_counts_as_a_page() {
    assert!(is_complete_page(PAGE));

    // The empty mount element of the client-only fallback
    assert!(!is_complete_page(&PAGE.replace(r#" data-server-rendered="true""#, "")));
    // Cut short
    assert!(!is_complete_page(&PAGE.replace("</html>", "")));
    // Page data that does not parse, or is not an Inertia page
    assert!(!is_complete_page(&PAGE.replace(
        r#"{"component":"Picker","props":{"status":null,"errors":{}}}"#,
        r#"{"compon"#
    )));
    assert!(!is_complete_page(&PAGE.replace("component", "components")));
}

#[test]
fn a_page_showing_one_visitors_flash_or_errors_is_not_shared() {
    assert!(is_shared_page(PAGE));

    assert!(!is_shared_page(
        &PAGE.replace(r#""status":null"#, r#""status":"Saved""#)
    ));
    assert!(!is_shared_page(
        &PAGE.replace(r#""errors":{}"#, r#""errors":{"name":"Required"}"#)
    ));
}

#[test]
fn a_page_with_flashed_data_is_not_shared() {
    let page = |flash: &str| {
        PAGE.replace(
            r#""component":"Picker","#,
            &format!(r#""component":"Picker","flash":{flash},"#),
        )
    };

    assert!(is_shared_page(&page("{}")));
    assert!(!is_shared_page(&page(r#"{"newApiKey":{"token":"1|htk_secret"}}"#)));
    assert!(!is_shared_page(&page(r#"{"accountLinkError":"expired"}"#)));
}

#[test]
fn the_page_data_is_not_confused_with_the_discord_embed() {
    let embed = r#"<script type="application/json" id="discord:component-embed">{"component":{"type":17}}</script>"#;
    let with_embed = |page: &str| page.replace("<body>", &format!("<head>{embed}</head><body>"));

    assert!(is_shared_page(&with_embed(PAGE)));
    assert!(!is_shared_page(&with_embed(
        &PAGE.replace(r#""status":null"#, r#""status":"Saved""#)
    )));
    assert!(!is_complete_page(&with_embed(&PAGE.replace("component", "components"))));
}

#[laravel::test(app = app_with_page_cache)]
async fn a_cached_page_still_remembers_the_visitors_language(app: Application) {
    store("page-html-test-home-pt_BR-system-v0", PAGE, 1_796_000_000).await;

    let visit = app.get("/pt-BR").await;
    visit.assert_ok().assert_see("rendered earlier");

    app.get("/")
        .with_cookies_from(&visit)
        .await
        .assert_redirect_to("/pt-BR");
}

#[test]
fn a_page_with_a_user_is_not_shared() {
    let page = |user: &str| {
        format!(
            r#"<script data-page="app" type="application/json">{{"component":"Picker","props":{{"auth":{{"user":{user}}},"errors":{{}}}}}}</script>"#
        )
    };

    assert!(app::http::middleware::is_shared_page(&page("null")));
    assert!(!app::http::middleware::is_shared_page(&page(
        r#"{"id":1,"name":"Fox"}"#
    )));
}

#[test]
fn only_a_page_rendered_by_the_apps_own_build_is_kept() {
    let page = r#"<a data-ssr-build="58cb1ad8" href="x">58cb1ad8</a>"#;

    assert!(is_rendered_by(page, "58cb1ad"));
    assert!(is_rendered_by(page, "58cb1ad8d50c3ba577afbb5aebf25b032c2192c9"));
    // An SSR process that is still on the previous build, or too old to say
    assert!(!is_rendered_by(page, "562fb362"));
    assert!(!is_rendered_by(PAGE, "58cb1ad"));
    assert!(is_rendered_by(PAGE, "dev"));
}
