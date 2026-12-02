use app::support::lang::{self, format, trans};
use laravel::testing::prelude::*;

#[laravel::test]
async fn placeholders_are_replaced(_app: Application) {
    let message = trans("en", "timestampPicker.howTo", &[("syntaxColName", "Syntax")]);

    assert!(message.contains("from the Syntax column"));
    assert!(!message.contains('{'));
}

#[laravel::test]
async fn missing_keys_return_the_key(_app: Application) {
    assert_eq!(trans("en", "timestampPicker.nope", &[]), "timestampPicker.nope");
}

#[laravel::test]
async fn unknown_locales_fall_back_to_english(_app: Application) {
    assert_eq!(trans("xx", "timestampPicker.picker.label.date", &[]), "Date");
}

#[laravel::test]
async fn converted_plurals_follow_the_count(_app: Application) {
    assert_eq!(
        trans("en", "profile.apiKeys.create.expiresInDays", &[("count", "1")]),
        "1 day"
    );
    assert_eq!(
        trans("en", "profile.apiKeys.create.expiresInDays", &[("count", "5")]),
        "5 days"
    );
}

#[laravel::test]
async fn plurals_use_cldr_categories(_app: Application) {
    let message = "{count, plural, one {# файл} few {# файла} many {# файлов} other {# файла}}";

    assert_eq!(format("ru", message, &[("count", "1")]), "1 файл");
    assert_eq!(format("ru", message, &[("count", "3")]), "3 файла");
    assert_eq!(format("ru", message, &[("count", "5")]), "5 файлов");
    assert_eq!(format("ru", message, &[("count", "21")]), "21 файл");

    let arabic = "{n, plural, zero {لا شيء} one {واحد} two {اثنان} few {# قليل} many {# كثير} other {# آخر}}";

    assert_eq!(format("ar", arabic, &[("n", "0")]), "لا شيء");
    assert_eq!(format("ar", arabic, &[("n", "2")]), "اثنان");
    assert_eq!(format("ar", arabic, &[("n", "7")]), "7 قليل");
    assert_eq!(format("ar", arabic, &[("n", "11")]), "11 كثير");
}

#[laravel::test]
async fn exact_matches_win_over_categories(_app: Application) {
    let message = "{count, plural, =0 {no files} one {# file} other {# files}}";

    assert_eq!(format("en", message, &[("count", "0")]), "no files");
    assert_eq!(format("en", message, &[("count", "1")]), "1 file");
}

#[laravel::test]
async fn apostrophes_only_quote_braces(_app: Application) {
    assert_eq!(format("en", "Discord's {name}", &[("name", "bot")]), "Discord's bot");
    assert_eq!(format("en", "It''s '{literal}'", &[]), "It's {literal}");
}

#[laravel::test]
async fn unsupported_or_broken_messages_are_returned_as_written(_app: Application) {
    assert_eq!(
        format("en", "{count, plural, one {# day}", &[("count", "1")]),
        "{count, plural, one {# day}"
    );
    assert_eq!(format("en", "{when, date, short}", &[]), "{when, date, short}");
    assert_eq!(format("en", "Hello {name}", &[]), "Hello {name}");
}

#[laravel::test]
async fn the_locale_is_chosen_from_accept_language(_app: Application) {
    assert_eq!(lang::resolve_locale(None), "en");
    assert_eq!(lang::resolve_locale(Some("xx-YY, en;q=0.5")), "en");
    assert_eq!(lang::resolve_locale(Some("*")), "en");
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
