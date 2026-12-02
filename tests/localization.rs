use laravel::testing::prelude::*;
use laravel_rust_i18n::laravel::translator;

// The formatting rules (CLDR plurals, quoting, broken messages) are tested in laravel-rust-i18n.
// These cover what this app owns: its catalogs and how the locale is chosen and shared.

#[laravel::test]
async fn placeholders_are_replaced(_app: Application) {
    let message = translator().trans("en", "timestampPicker.howTo", &[("syntaxColName", "Syntax")]);

    assert!(message.contains("from the Syntax column"));
    assert!(!message.contains('{'));
}

#[laravel::test]
async fn missing_keys_return_the_key(_app: Application) {
    assert_eq!(
        translator().trans("en", "timestampPicker.nope", &[]),
        "timestampPicker.nope"
    );
}

#[laravel::test]
async fn unknown_locales_fall_back_to_english(_app: Application) {
    assert_eq!(
        translator().trans("xx", "timestampPicker.picker.label.date", &[]),
        "Date"
    );
}

#[laravel::test]
async fn converted_plurals_follow_the_count(_app: Application) {
    let key = "profile.apiKeys.create.expiresInDays";

    assert_eq!(translator().trans("en", key, &[("count", "1")]), "1 day");
    assert_eq!(translator().trans("en", key, &[("count", "5")]), "5 days");
}

#[laravel::test]
async fn the_locale_is_chosen_from_accept_language(_app: Application) {
    assert_eq!(translator().resolve_locale(None), "en");
    assert_eq!(translator().resolve_locale(Some("xx-YY, en;q=0.5")), "en");
    assert_eq!(translator().resolve_locale(Some("*")), "en");
}

#[laravel::test]
async fn converted_locales_are_served(_app: Application) {
    let i18n = translator();

    assert_eq!(i18n.resolve_locale(Some("pt-BR,en;q=0.5")), "pt_BR");
    assert_eq!(i18n.resolve_locale(Some("uk")), "uk");
    assert_eq!(i18n.resolve_locale(Some("sr-Latn-RS,en;q=0.5")), "sr");
    assert_eq!(i18n.resolve_locale(Some("sr-RS")), "sr");
    assert_eq!(i18n.trans("uk", "global.nav.menu", &[]), "Меню");
    assert_eq!(
        i18n.trans("ru", "profile.apiKeys.create.expiresInDays", &[("count", "3")]),
        "3 дня"
    );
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
        .equals("translations.timestampPicker.picker.label.date", "Date");
}
