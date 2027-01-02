use laravel::lang;
use laravel::testing::prelude::*;
use laravel_rust_i18n::laravel::get_in;

// The formats (placeholders, plural forms) are tested in laravel-rust-i18n and the framework.
// These cover what this app owns: its catalogs and how the locale is chosen and shared.

#[laravel::test]
async fn placeholders_are_replaced(_app: Application) {
    let message = lang::get!("timestampPicker.howTo", syntaxColName = "Syntax");

    assert!(message.contains("from the Syntax column"));
    assert!(!message.contains(":syntaxColName"));
}

#[laravel::test]
async fn unknown_locales_fall_back_to_english(_app: Application) {
    assert_eq!(get_in("xx", "timestampPicker.picker.label.date"), "Date");
}

#[laravel::test]
async fn plurals_follow_the_count(_app: Application) {
    let days = |count: u32| {
        let key = "profile.apiKeys.create.expiresInDays";

        lang::choice!(count, key, key)
    };

    assert_eq!(days(1), "1 day");
    assert_eq!(days(5), "5 days");

    lang::set_locale("ru");

    assert_eq!(days(3), "3 дня");
}

#[laravel::test]
async fn languages_are_served_to_the_browsers_that_ask(app: Application) {
    for (header, route) in [
        ("pt-BR,en;q=0.5", "/pt-BR"),
        ("uk", "/uk"),
        ("sr-Latn-RS,en;q=0.5", "/sr"),
        ("sr-RS", "/sr"),
        ("xx-YY, en;q=0.5", "/en"),
        ("*", "/en"),
    ] {
        app.get("/")
            .header("accept-language", header)
            .await
            .assert_redirect_to(route);
    }

    assert_eq!(get_in("uk", "global.nav.menu"), "Меню");
}

#[laravel::test]
async fn the_localization_page_shares_translations(app: Application) {
    app.get("/localization")
        .header("accept-language", "en")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Localization")
        .equals("locale", "en")
        .satisfies("translations", |shared: serde_json::Value| {
            shared["timestampPicker.picker.label.date"] == "Date"
        });
}
