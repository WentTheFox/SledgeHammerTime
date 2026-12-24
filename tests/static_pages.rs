use laravel::testing::prelude::*;

fn app_with_a_discord_client() -> Application {
    app::testing::configure().with_env("DISCORD_CLIENT_ID", "1234").create()
}

#[laravel::test]
async fn the_legal_page_is_served_in_the_language_of_the_url(app: Application) {
    app.get("/de/legal")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Legal/IndexComponent")
        .equals("locale", "de");
}

#[laravel::test]
async fn the_legal_page_without_a_language_follows_the_browser(app: Application) {
    app.get("/legal")
        .header("accept-language", "fr")
        .await
        .assert_redirect_to("/fr/legal");
    app.get("/fr/legal")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Legal/IndexComponent")
        .equals("locale", "fr");
}

#[laravel::test]
async fn the_add_bot_page_carries_its_translations(app: Application) {
    app.get("/en/add-bot")
        .await
        .assert_ok()
        .assert_inertia()
        .component("AddApp/IndexComponent")
        .satisfies("translations", |shared: serde_json::Value| {
            shared["addApp.title"].is_string()
        });
}

#[laravel::test(app = app_with_a_discord_client)]
async fn installing_on_an_account_goes_to_discord(app: Application) {
    app.get("/en/add-bot/user").await.assert_redirect_to(
        "https://discord.com/oauth2/authorize?client_id=1234&permissions=0&scope=applications.commands&integration_type=1",
    );
}

#[laravel::test(app = app_with_a_discord_client)]
async fn installing_in_a_server_goes_to_discord_from_any_language(app: Application) {
    app.get("/ja/add-bot/guild").await.assert_redirect_to(
        "https://discord.com/oauth2/authorize?client_id=1234&permissions=0&scope=bot%20applications.commands&integration_type=0",
    );
}

#[laravel::test(app = app_with_a_discord_client)]
async fn an_unknown_install_type_is_not_found(app: Application) {
    app.get("/en/add-bot/channel").await.assert_not_found();
}

#[laravel::test]
async fn without_a_discord_client_there_is_nothing_to_install(app: Application) {
    app.get("/en/add-bot/user").await.assert_not_found();
}

#[laravel::test]
async fn a_page_under_an_unknown_language_is_not_found(app: Application) {
    app.get("/klingon/legal").await.assert_redirect_to("/en/klingon/legal");
    app.get("/en/klingon/legal").await.assert_not_found();
    app.get("/klingon/add-bot/user")
        .await
        .assert_redirect_to("/en/klingon/add-bot/user");
    app.get("/en/klingon/add-bot/user").await.assert_not_found();
}

#[laravel::test]
async fn an_outdated_language_spelling_redirects_on_every_page(app: Application) {
    app.get("/pt_BR/legal?x=1").await.assert_redirect_to("/pt-BR/legal?x=1");
}

#[laravel::test]
async fn ignored_paths_are_not_swallowed_by_the_language_placeholder(app: Application) {
    for path in ["/bot-login", "/frontend", "/oauth"] {
        app.get(path).await.assert_not_found();
    }
}

#[laravel::test]
async fn fixed_paths_win_over_the_language_placeholder(app: Application) {
    app.get("/legal").await.assert_redirect_to("/en/legal");
    app.get("/en/legal").await.assert_ok();
    app.get("/up").await.assert_ok();
    app.get("/status")
        .header("accept", "application/json")
        .await
        .assert_ok();
}

#[laravel::test]
async fn the_design_gallery_is_a_page_in_every_language(app: Application) {
    app.get("/en/design")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Design/IndexComponent");
    app.get("/design").await.assert_redirect_to("/en/design");
}

#[laravel::test(app = app_with_a_discord_client)]
async fn every_page_carries_the_labels_its_navigation_needs(app: Application) {
    for uri in [
        "/en",
        "/en/legal",
        "/en/design",
        "/en/add-bot",
        "/en/app",
        "/en/api",
        "/localization",
    ] {
        app.get(uri)
            .await
            .assert_ok()
            .assert_inertia()
            .satisfies("translations", |shared: serde_json::Value| {
                shared["actions.home"] == "Home"
            })
            .satisfies("translations", |shared: serde_json::Value| {
                shared["actions.log_in"] == "Log In"
            })
            .satisfies("translations", |shared: serde_json::Value| {
                shared["botInfo.heading"] == "Discord App"
            });
    }
}

fn app_with_a_discord_invite() -> Application {
    app::testing::configure()
        .with_env("DISCORD_INVITE_URL", "https://discord.gg/example")
        .create()
}

#[laravel::test(app = app_with_a_discord_invite)]
async fn a_missing_page_gets_the_sites_not_found_page(app: Application) {
    // One path that no language matches, one below a language that no route answers
    app.get("/definitely-not-a-page")
        .await
        .assert_redirect_to("/en/definitely-not-a-page");
    for path in ["/en/definitely-not-a-page", "/de/definitely-not-a-page"] {
        app.get(path)
            .await
            .assert_status(404)
            .assert_inertia()
            .component("Error")
            .equals("error.status", 404)
            .equals("discordInviteUrl", "https://discord.gg/example")
            .satisfies("translations", |shared: serde_json::Value| {
                shared["global.notFound.suggestions.heading"].is_string()
            });
    }
}
