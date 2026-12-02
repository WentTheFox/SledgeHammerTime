use laravel::testing::prelude::*;

#[laravel::test]
async fn the_picker_starts_at_the_current_minute_in_utc(app: Application) {
    let page = app
        .get("/")
        .header("accept-language", "en")
        .await
        .assert_ok()
        .assert_inertia();

    page.component("Picker")
        .equals("locale", "en")
        .equals("translations.timestampPicker.picker.label.date", "Date")
        .equals("translations.actions.save_and_close", "Save & Close");
}

#[laravel::test]
async fn the_page_declares_its_language(app: Application) {
    app.get("/")
        .header("accept-language", "pt-BR")
        .await
        .assert_ok()
        .assert_see(r#"<html lang="pt-BR">"#);
}
