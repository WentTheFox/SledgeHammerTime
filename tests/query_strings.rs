use laravel::testing::prelude::*;

#[laravel::test]
async fn a_public_page_drops_the_parameters_it_does_not_use(app: Application) {
    app.get("/en/legal?utm_source=x&amp=1")
        .await
        .assert_redirect_to("/en/legal");
    app.get("/en/app?x=1").await.assert_redirect_to("/en/app");
    app.get("/en?utm_source=x").await.assert_redirect_to("/en");
}

#[laravel::test]
async fn the_picker_keeps_its_own_parameters(app: Application) {
    app.get("/en?t=1790000000&x=1&tz=Europe%2FBudapest")
        .await
        .assert_redirect_to("/en?t=1790000000&tz=Europe%2FBudapest");
}

#[laravel::test]
async fn variants_of_a_page_are_not_indexed(app: Application) {
    app.get("/en?t=1790000000")
        .await
        .assert_ok()
        .assert_header("x-robots-tag", "noindex");
    app.get("/en/api?amp")
        .await
        .assert_ok()
        .assert_header("x-robots-tag", "noindex");
}

#[laravel::test]
async fn plain_pages_and_other_routes_are_left_alone(app: Application) {
    let response = app.get("/en/legal").await;
    assert!(response.assert_ok().headers().get("x-robots-tag").is_none());
    app.get("/frontend/ntp?cb=1").await.assert_ok();
}
