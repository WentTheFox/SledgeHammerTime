//! Needs a running SSR server (`pnpm run build:ssr && node bootstrap/ssr/app.js`, or the Vite dev server): run it with
//! `cargo test --test page_cache_ssr -- --ignored`
use laravel::cache;
use laravel::testing::prelude::*;
use serde_json::Value;

fn app_with_ssr_and_page_cache() -> Application {
    app::testing::configure()
        .with_envs([
            ("APP_PAGE_CACHE_ENABLED", "true"),
            ("INERTIA_SSR", "true"),
            ("GIT_COMMIT_HASH", "test"),
        ])
        .create()
}

#[ignore = "needs a running SSR server"]
#[laravel::test(app = app_with_ssr_and_page_cache)]
async fn a_server_rendered_page_is_stored_and_served_again(app: Application) {
    // The first visit renders the page through the SSR server and stores it
    app.get("/en")
        .await
        .assert_ok()
        .assert_see(r#"data-server-rendered="true""#)
        .assert_header_present("last-modified")
        .assert_header("cache-control", "public, max-age=0, must-revalidate");

    assert!(cache::get::<Value>("page-html-test-en-v0").await.unwrap().is_some());

    app.get("/en")
        .await
        .assert_ok()
        .assert_see(r#"data-server-rendered="true""#)
        .assert_header_present("last-modified");
}
