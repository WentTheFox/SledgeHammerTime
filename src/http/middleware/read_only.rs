use laravel::axum::http::{HeaderValue, StatusCode, header};
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel_rust_i18n::laravel::translator;
use serde_json::json;

use crate::config::site::Site;
use crate::support::{locales, read_only};

/// Pages that change something although they are only fetched
const WRITING_GET_PATTERNS: [&str; 5] = [
    "bot-login/*",
    "*/oauth/callback/*",
    "*/oauth/callback-auth/*",
    "oauth/callback/*",
    "oauth/callback-auth/*",
];

/// Posts that only read
const READING_POST_PATTERNS: [&str; 2] = [
    "internal/keys/validate",
    // only sets the visitor's preferences cookie
    "frontend/local-settings",
];

/// While the app is read-only (a deploy window, or a cutover to a new server) writes are answered with a 503
#[middleware]
pub async fn block_writes_in_read_only_mode(request: Request, next: Next) -> Response {
    if !read_only::is_active() || !is_write(&request) {
        return next.run(request).await;
    }

    let configured = read_only::is_configured();
    let mut response = if request.wants_json() {
        let message = if configured {
            "This instance is read-only, changes are not accepted."
        } else {
            "The service is temporarily read-only while an update is being applied."
        };

        (StatusCode::SERVICE_UNAVAILABLE, Json(json!({ "message": message }))).into_response()
    } else {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
            maintenance_page(&request),
        )
            .into_response()
    };

    // A long read-only period carries no Retry-After, so that clients do not sit in retry loops
    if !configured {
        response
            .headers_mut()
            .insert(header::RETRY_AFTER, HeaderValue::from(read_only::RETRY_AFTER_SECONDS));
    }

    response
}

fn is_write(request: &Request) -> bool {
    if READING_POST_PATTERNS.iter().any(|pattern| request.resembles(pattern)) {
        return false;
    }

    if !matches!(request.method().as_str(), "GET" | "HEAD" | "OPTIONS") {
        return true;
    }

    WRITING_GET_PATTERNS.iter().any(|pattern| request.resembles(pattern))
}

/// A page that stands on its own: it has to render while the build is being swapped during a deploy
fn maintenance_page(request: &Request) -> String {
    let locale = locales::for_request(request);
    let i18n = translator();
    let t = |key: &str| escape(&i18n.trans(locale, &format!("global.maintenanceMode.{key}"), &[]));
    let config = laravel::config();
    let site = config.section::<Site>();

    let (help, button_url, button) = match &site.discord_invite_url {
        Some(url) => (t("content.joinSupportServer"), url.clone(), t("supportServerButton")),
        None => (
            t("content.contactDeveloper"),
            site.developer_contact_url.clone(),
            t("contactDeveloperButton"),
        ),
    };
    let status_button = site
        .status_page_url
        .as_deref()
        .filter(|url| !url.is_empty())
        .map(|url| {
            format!(
                r#"<a class="btn" href="{}" target="_blank" rel="noopener noreferrer">{}</a>"#,
                escape(url),
                t("statusPageButton")
            )
        })
        .unwrap_or_default();

    format!(
        r#"<!DOCTYPE html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<noscript><meta http-equiv="refresh" content="10"></noscript>
<title>{heading}</title>
<style>
:root {{ color-scheme: light dark; --accent: #5865f2; }}
body {{ margin: 0; min-height: 100vh; display: flex; align-items: center; justify-content: center; padding: 16px; font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif; }}
.card {{ max-width: 32rem; padding: 1.5rem; border: 1px solid rgba(128,128,128,.3); border-radius: .5rem; }}
.actions {{ display: flex; flex-wrap: wrap; gap: .5rem; }}
.btn {{ padding: .4rem .8rem; border: 1px solid rgba(128,128,128,.5); border-radius: .3rem; color: inherit; text-decoration: none; background: none; font: inherit; cursor: pointer; }}
.btn-primary {{ background: var(--accent); border-color: var(--accent); color: #fff; }}
</style>
</head>
<body>
<main class="card">
<h1>{heading}</h1>
<p>{please_wait}</p>
<p>{help}</p>
<div class="actions">
<a class="btn btn-primary" href="{button_url}">{button}</a>
{status_button}
<button class="btn" id="reload-btn" type="button">{reload}</button>
</div>
</main>
<script>
document.getElementById('reload-btn').addEventListener('click', function () {{ location.reload(); }});
setTimeout(function () {{ location.reload(); }}, 10000);
</script>
</body>
</html>"#,
        lang = escape(locale),
        heading = t("heading"),
        please_wait = t("content.pleaseWait"),
        button_url = escape(&button_url),
        reload = t("reloadButton"),
    )
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
