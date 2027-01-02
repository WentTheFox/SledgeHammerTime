use app::models::User;
use laravel::testing::prelude::*;
use serde_json::json;

const SESSION_ID: &str = "Zk3vQ9pLm2Xc7Rt5Yb8Nw4Hs6Jd1Fg0AaBbCcDdE";

fn session_cookie(app: &Application) -> String {
    app.config().session.cookie.clone()
}

fn session_of(user: &User, expires_in: i64) -> String {
    let id = user.id.to_string();
    let data = format!(
        "a:1:{{s:50:\"login_web_59ba36addc2b2f9401580f014c7f58ea4e30989d\";s:{}:\"{id}\";}}",
        id.len()
    );

    json!({ "data": data, "expires": laravel::now().timestamp().as_second() + expires_in }).to_string()
}

#[laravel::test]
async fn a_session_from_the_php_app_logs_its_user_in(app: Application) {
    let user = User::factory().create().await.unwrap();

    let adopted = app
        .get("/frontend/user-info")
        .cookie(&session_cookie(&app), SESSION_ID)
        .cookie(SESSION_ID, session_of(&user, 3600))
        .await;
    adopted.assert_ok().assert_cookie_expired(SESSION_ID);

    let later = app.get("/frontend/user-info").with_cookies_from(&adopted).await;
    assert_eq!(later.assert_ok().json()["id"], user.id.to_string());
}

#[laravel::test]
async fn an_expired_session_from_the_php_app_is_only_removed(app: Application) {
    let user = User::factory().create().await.unwrap();

    let response = app
        .get("/frontend/user-info")
        .cookie(&session_cookie(&app), SESSION_ID)
        .cookie(SESSION_ID, session_of(&user, -60))
        .await;
    response.assert_ok().assert_cookie_expired(SESSION_ID);

    let later = app.get("/frontend/user-info").with_cookies_from(&response).await;
    assert!(later.assert_ok().json().is_null());
}

#[laravel::test]
async fn the_session_of_a_deleted_user_logs_nobody_in(app: Application) {
    let user = User::factory().create().await.unwrap();
    let data = session_of(&user, 3600);
    user.delete().await.unwrap();

    let response = app
        .get("/frontend/user-info")
        .cookie(&session_cookie(&app), SESSION_ID)
        .cookie(SESSION_ID, data)
        .await;

    let later = app.get("/frontend/user-info").with_cookies_from(&response).await;
    assert!(later.assert_ok().json().is_null());
}

#[laravel::test]
async fn a_data_cookie_the_session_cookie_does_not_point_at_is_ignored(app: Application) {
    let user = User::factory().create().await.unwrap();

    let response = app
        .get("/frontend/user-info")
        .cookie(SESSION_ID, session_of(&user, 3600))
        .await;

    let later = app.get("/frontend/user-info").with_cookies_from(&response).await;
    assert!(later.assert_ok().json().is_null());
}
