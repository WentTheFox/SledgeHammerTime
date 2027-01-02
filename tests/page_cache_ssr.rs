//! Needs a running SSR server (`pnpm run build:ssr && node bootstrap/ssr/app.js`, or the Vite dev server): run it with
//! `cargo test --test page_cache_ssr -- --ignored`
use laravel::auth::social::{self, Provider};
use laravel::cache;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// The commit the SSR bundle was built from, which is what a plain `pnpm run build:ssr` puts into it
fn commit() -> String {
    let output = std::process::Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .expect("git runs");

    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

fn app_with_ssr_and_page_cache() -> Application {
    app::testing::configure()
        .with_envs([
            ("APP_PAGE_CACHE_ENABLED", "true"),
            ("INERTIA_SSR", "true"),
            ("GIT_COMMIT_HASH", &commit()),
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

    let key = format!("page-html-{}-home-en-system-v0", commit());
    assert!(cache::get::<Value>(&key).await.unwrap().is_some());

    app.get("/en")
        .await
        .assert_ok()
        .assert_see(r#"data-server-rendered="true""#)
        .assert_header_present("last-modified");
}

#[ignore = "needs a running SSR server"]
#[laravel::test(app = app_with_ssr_and_page_cache)]
async fn flash_data_is_not_served_to_other_visitors(app: Application) {
    let _social = social::fake().with(
        Provider::new("discord"),
        social::User::fake("111").raw(json!({ "username": "fox", "discriminator": "0" })),
    );
    let login = app.get("/oauth/callback/discord").await;
    // A linking callback nobody started leaves an error message in the flash data
    app.get("/oauth/callback-auth/discord")
        .with_cookies_from(&login)
        .await
        .assert_redirect();

    app.get("/en")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_see("accountLinkError");
    app.get("/en").await.assert_ok().assert_dont_see("accountLinkError");
}
