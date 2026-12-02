use app::support::locales;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel_rust_i18n::Translator;

#[laravel::test]
async fn the_picker_starts_at_the_current_minute_in_utc(app: Application) {
    let page = app.get("/en").await.assert_ok().assert_inertia();

    page.component("Picker")
        .equals("locale", "en")
        .equals("translations.timestampPicker.picker.label.date", "Date")
        .equals("translations.actions.save_and_close", "Save & Close");
}

#[laravel::test]
async fn the_picker_time_is_cut_to_the_minute(app: Application) {
    app.travel_to("2026-12-02T10:20:45Z".parse::<Timestamp>().unwrap());

    app.get("/en")
        .await
        .assert_inertia()
        .equals("initialUtcDate", "2026-12-02")
        .equals("initialUtcTime", "10:20:00")
        .equals("initialTimestamp", 1_796_206_800);
}

#[laravel::test]
async fn the_page_declares_its_language(app: Application) {
    app.get("/pt-BR")
        .await
        .assert_ok()
        .assert_see(r#"<html lang="pt-BR" dir="ltr">"#);
}

#[laravel::test]
async fn a_language_segment_picks_the_catalog_locale(app: Application) {
    app.get("/zh")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("locale", "zh_CN")
        .equals("languageTag", "zh-CN");
}

#[laravel::test]
async fn the_home_page_redirects_to_the_browsers_language(app: Application) {
    app.get("/")
        .header("accept-language", "pt-BR,pt;q=0.9,en;q=0.8")
        .await
        .assert_redirect_to("/pt-BR");
}

#[laravel::test]
async fn the_home_page_falls_back_to_english(app: Application) {
    app.get("/")
        .header("accept-language", "tlh")
        .await
        .assert_redirect_to("/en");
}

#[laravel::test]
async fn the_redirect_keeps_the_query(app: Application) {
    app.get("/?t=1700000000&tz=UTC")
        .header("accept-language", "hu")
        .await
        .assert_redirect_to("/hu?t=1700000000&tz=UTC");
}

#[laravel::test]
async fn an_outdated_language_segment_redirects_to_the_current_one(app: Application) {
    app.get("/zh-CN").await.assert_redirect_to("/zh");
}

#[laravel::test]
async fn the_language_last_visited_wins_over_the_browser(app: Application) {
    let first = app.get("/de").await;
    first.assert_ok();

    app.get("/")
        .with_cookies_from(&first)
        .header("accept-language", "fr")
        .await
        .assert_redirect_to("/de");
}

#[laravel::test]
async fn the_head_describes_the_page_for_search_and_sharing(app: Application) {
    app.get("/pt-BR")
        .await
        .assert_ok()
        .assert_see(r#"<link rel="canonical" href="http://localhost:8000/pt-BR">"#)
        .assert_see(r#"<link rel="alternate" hreflang="zh-TW" href="http://localhost:8000/zh-TW">"#)
        .assert_see(r#"<link rel="alternate" hreflang="x-default" href="http://localhost:8000/en">"#)
        .assert_see(r#"<meta property="og:locale" content="pt_BR">"#)
        .assert_see(r#"<meta property="og:image" content="http://localhost:8000/logos/social.png">"#)
        .assert_see(r#"<link rel="icon" href="/logos/logo.png">"#)
        .assert_see("Gere indicadores de timestamp para mensagens do Discord");
}

#[laravel::test]
async fn files_in_public_are_not_taken_for_languages(app: Application) {
    app.get("/robots.txt").await.assert_ok().assert_see("User-agent");
    app.get("/favicon.ico").await.assert_ok();
}

#[laravel::test]
async fn an_unknown_language_is_not_found(app: Application) {
    app.get("/klingon").await.assert_not_found();
}

#[laravel::test]
async fn every_language_url_shows_a_translated_catalog_with_language_settings(app: Application) {
    let config: serde_json::Value = serde_json::from_str(include_str!("../lang/config.json")).unwrap();

    for (route, locale) in locales::routes() {
        let tag = Translator::language_tag(locale);

        assert!(
            config["languages"].get(&tag).is_some(),
            "/{route} has no entry in lang/config.json for {tag}"
        );
        app.get(&format!("/{route}"))
            .await
            .assert_ok()
            .assert_inertia()
            .equals("locale", locale)
            .has("translations.global.changeLanguage");
    }
}
