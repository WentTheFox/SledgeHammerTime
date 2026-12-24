use app::models::PageView;
use app::support::browsers::{Client, estimate_current_version};
use laravel::model::create;
use laravel::testing::prelude::*;

const BROWSER: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/152.0.0.0 Safari/537.36";

fn disabled() -> Application {
    app::testing::configure()
        .with_env("ANALYTICS_ENABLED", "false")
        .create()
}

async fn views() -> Vec<PageView> {
    PageView::query().get().await.unwrap()
}

async fn visit(app: &Application, path: &str) {
    app.get(path)
        .header("user-agent", BROWSER)
        .header("sec-fetch-mode", "navigate")
        .header("accept-language", "en")
        .await;
}

#[laravel::test]
async fn opening_a_page_counts_one_visit_in_its_language(app: Application) {
    visit(&app, "/pt-BR/legal").await;
    visit(&app, "/en/app").await;

    let views = views().await;
    assert_eq!(views.len(), 2);
    let legal = views
        .iter()
        .find(|view| view.route_name.as_deref() == Some("legal"))
        .unwrap();
    assert_eq!(legal.locale.as_deref(), Some("pt_BR"));
    assert_eq!(legal.amount, 1);
    assert!(!legal.is_crawler);
    assert!(views.iter().any(|view| view.route_name.as_deref() == Some("botInfo")));
}

#[laravel::test]
async fn pages_that_are_not_pages_are_not_counted(app: Application) {
    visit(&app, "/robots.txt").await;
    visit(&app, "/add-bot").await;
    visit(&app, "/nope").await;
    visit(&app, "/xx/legal").await;
    visit(&app, "/en/nope").await;
    visit(&app, "/legal").await;

    assert!(views().await.is_empty());
}

#[laravel::test]
async fn the_add_bot_page_has_its_language_and_the_status_page_has_none(app: Application) {
    visit(&app, "/en/add-bot").await;
    app.get("/status").await;

    let views = views().await;
    let add_bot = views
        .iter()
        .find(|view| view.route_name.as_deref() == Some("addBot"))
        .expect("the add bot page is counted");
    assert_eq!(add_bot.locale.as_deref(), Some("en"));
    let status = views
        .iter()
        .find(|view| view.route_name.as_deref() == Some("status"))
        .expect("the status page is counted");
    assert_eq!(status.locale, None);
    assert!(views.iter().all(|view| !view.is_crawler));
}

#[laravel::test]
async fn programs_are_told_apart_from_people(app: Application) {
    app.get("/en/legal")
        .header("user-agent", "Googlebot/2.1 (+http://www.google.com/bot.html)")
        .await;
    app.get("/en/legal").header("user-agent", BROWSER).await;

    let views = views().await;
    assert_eq!(views.len(), 2);
    assert_eq!(
        views.iter().filter(|view| view.is_crawler).count(),
        2,
        "a browser without browser headers is synthetic"
    );
}

#[laravel::test(app = disabled)]
async fn nothing_is_counted_when_analytics_is_off(app: Application) {
    visit(&app, "/en/legal").await;

    assert!(views().await.is_empty());
    app.get("/en/analytics").await.assert_status(404);
    app.get("/frontend/analytics").await.assert_status(404);
}

#[laravel::test]
async fn the_analytics_numbers_add_up_per_page_language_and_kind_of_visitor(app: Application) {
    let today = laravel::time::today();
    for (route, locale, crawler, amount) in [
        ("legal", "de", false, 3),
        ("legal", "de", true, 1),
        ("home", "en", false, 5),
    ] {
        create!(PageView {
            route_name: Some(route),
            locale: Some(locale),
            amount,
            date: today,
            is_crawler: crawler,
            ..
        })
        .await
        .unwrap();
    }
    create!(PageView {
        route_name: Some("legal"),
        amount: 100,
        date: laravel::time::civil::date(2000, 1, 1),
        ..
    })
    .await
    .unwrap();

    let body = app.get("/frontend/analytics").await.assert_ok().json();

    assert_eq!(body["windowDays"], 90);
    assert_eq!(body["routeBreakdown"][0]["route"], "home");
    assert_eq!(body["routeBreakdown"][0]["total"], 5);
    assert_eq!(body["routeBreakdown"].as_array().unwrap().len(), 3);
    assert_eq!(body["localeBreakdown"].as_array().unwrap().len(), 3);
    assert_eq!(body["dailyTotals"][0]["date"], today.to_string());
    app.get("/en/analytics")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Analytics/IndexComponent")
        .satisfies("translations", |shared: serde_json::Value| {
            shared["analytics.heading"].is_string()
        });
}

#[laravel::test]
async fn a_days_visits_are_summed_into_one_row_per_page(app: Application) {
    let today = laravel::time::today();
    for _ in 0..3 {
        create!(PageView {
            route_name: Some("legal"),
            locale: Some("de"),
            date: today,
            ..
        })
        .await
        .unwrap();
    }
    create!(PageView {
        route_name: Some("legal"),
        locale: Some("de"),
        date: today,
        is_crawler: true,
        ..
    })
    .await
    .unwrap();

    app.command("analytics:compress-page-views").await.assert_successful();

    let mut views = views().await;
    views.sort_by_key(|view| view.is_crawler);
    assert_eq!(views.len(), 2);
    assert_eq!((views[0].amount, views[0].is_crawler), (3, false));
    assert_eq!((views[1].amount, views[1].is_crawler), (1, true));
}

fn client(user_agent: &str) -> Client {
    Client {
        user_agent: Some(user_agent.to_owned()),
        sec_fetch_mode: Some("navigate".to_owned()),
        accept_language: Some("en".to_owned()),
    }
}

const NOW: i64 = 1_790_424_000; // 2026-09-26 12:00 UTC

#[test]
fn versions_follow_the_release_cadence() {
    assert_eq!(estimate_current_version("Chrome", 1_756_771_200), 140);
    assert_eq!(estimate_current_version("Chrome", NOW), 153);
    assert_eq!(estimate_current_version("Firefox", NOW), 156);
}

#[test]
fn browsers_posing_with_long_outdated_versions_are_programs() {
    for agent in [
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
        "Mozilla/5.0 (Windows NT 6.1; WOW64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/35.0.1916.153 Safari/537.36",
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:121.0) Gecko/20100101 Firefox/121.0",
    ] {
        assert!(client(agent).is_crawler(NOW), "{agent}");
    }
}

#[test]
fn current_esr_and_other_browsers_are_people() {
    for agent in [
        BROWSER,
        "Mozilla/5.0 (X11; Linux x86_64; rv:128.0) Gecko/20100101 Firefox/128.0",
        "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/19.0 Safari/605.1.15",
    ] {
        assert!(!client(agent).is_crawler(NOW), "{agent}");
    }
    assert!(!Client::default().is_crawler(NOW));
}

#[test]
fn a_browser_without_browser_headers_is_a_program() {
    let mut bare = client(BROWSER);
    bare.sec_fetch_mode = None;
    assert!(bare.is_crawler(NOW));
}
