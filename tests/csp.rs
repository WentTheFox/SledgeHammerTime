use app::support::csp::{build, inline_script_hashes, reporting_endpoints};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use laravel::testing::prelude::*;
use sha2::{Digest, Sha256};

fn hash(script: &str) -> String {
    format!("'sha256-{}'", STANDARD.encode(Sha256::digest(script.as_bytes())))
}

#[test]
fn executable_inline_scripts_are_hashed_exactly_as_they_appear() {
    let ziggy = r#"const Ziggy={"url":"https:\/\/hammertime.cyou","port":null};"#;
    let other = "\n  window.dataLayer = [];\n";
    let html = format!(
        "<html><head><script type=\"text/javascript\">{ziggy}</script><script>{other}</script><script type='module'>import \"/x.js\";</script></head></html>"
    );

    assert_eq!(
        inline_script_hashes(&html),
        [hash(ziggy), hash(other), hash("import \"/x.js\";")]
    );
}

#[test]
fn external_scripts_data_blocks_empty_scripts_and_duplicates_are_left_out() {
    let html = "<script src=\"/build/app.js\" type=\"module\"></script>\
        <script type=\"module\" crossorigin src='/build/x.js'></script>\
        <script data-page=\"app\" type=\"application/json\">{\"component\":\"Picker\"}</script>\
        <script type=\"importmap\">{\"imports\":{}}</script>\
        <script>   </script>\
        <script>var a=1;</script><script>var a=1;</script>";

    assert_eq!(inline_script_hashes(html), [hash("var a=1;")]);
    assert!(inline_script_hashes("<html><body>hi</body></html>").is_empty());
}

#[test]
fn the_policy_allows_only_this_site_and_the_listed_hashes_for_scripts() {
    let policy = build(&[hash("a"), hash("b")], "https://csp.example/r", "", "");

    assert!(policy.contains(&format!("script-src 'self' {} {};", hash("a"), hash("b"))));
    for part in [
        "script-src-attr 'none'",
        "object-src 'none'",
        "https://seccdn.libravatar.org",
        "https://cdn.discordapp.com",
        "style-src 'self' 'unsafe-inline' https://fonts.googleapis.com",
        "font-src 'self' data: https://fonts.gstatic.com",
        "https://crowdin-static.cf-downloads.crowdin.com",
        "report-uri https://csp.example/r; report-to csp-endpoint",
    ] {
        assert!(policy.contains(part), "{part} is missing from {policy}");
    }
    assert!(!policy.contains("unsafe-eval") && !policy.contains("script-src 'self' 'unsafe-inline'"));
    assert_eq!(
        reporting_endpoints("https://csp.example/r"),
        "csp-endpoint=\"https://csp.example/r\""
    );
}

fn reporting() -> Application {
    app::testing::configure()
        .with_env("CSP_REPORT_URI", "https://csp.example/r")
        .create()
}

fn enforcing() -> Application {
    app::testing::configure()
        .with_envs([("CSP_REPORT_URI", "https://csp.example/r"), ("CSP_ENFORCE", "true")])
        .create()
}

#[laravel::test(app = reporting)]
async fn pages_get_the_report_only_policy_computed_from_their_body(app: Application) {
    let response = app.get("/en/legal").await;
    response
        .assert_ok()
        .assert_header("reporting-endpoints", "csp-endpoint=\"https://csp.example/r\"");

    let policy = response
        .header("content-security-policy-report-only")
        .expect("a policy");
    assert!(policy.contains("report-uri https://csp.example/r"));
    assert!(response.header("content-security-policy").is_none());
}

#[laravel::test(app = enforcing)]
async fn the_policy_is_enforced_when_asked_to(app: Application) {
    let response = app.get("/en/legal").await;

    assert!(response.header("content-security-policy").is_some());
    assert!(response.header("content-security-policy-report-only").is_none());
}

#[laravel::test(app = reporting)]
async fn only_pages_get_a_policy(app: Application) {
    let json = app.get("/frontend/ntp").await;
    assert!(json.header("content-security-policy-report-only").is_none());
    let redirect = app.get("/en/legal?utm=1").await;
    assert!(redirect.header("content-security-policy-report-only").is_none());
}

#[laravel::test]
async fn without_a_report_endpoint_there_is_no_policy(app: Application) {
    assert!(
        app.get("/en/legal")
            .await
            .header("content-security-policy-report-only")
            .is_none()
    );
}

#[test]
fn configured_image_hosts_are_added_to_the_built_in_ones() {
    let policy = build(
        &[],
        "https://csp.example/r",
        " https://one.example  https://two.example ",
        "",
    );

    assert!(policy.contains("https://cdn.discordapp.com"));
    assert!(policy.contains(" https://one.example https://two.example; font-src"));
}
