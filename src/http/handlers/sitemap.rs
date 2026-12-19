use laravel::cache;
use laravel::prelude::*;
use std::time::Duration;

use crate::support::locales;

const CACHE_KEY: &str = "sitemap-xml";
const PAGES: [(&str, &str, &str); 6] = [
    ("", "weekly", "1.0"),
    ("/app", "monthly", "0.8"),
    ("/api", "monthly", "0.6"),
    ("/add-bot", "monthly", "0.7"),
    ("/analytics", "daily", "0.5"),
    ("/legal", "monthly", "0.1"),
];

pub async fn show() -> laravel::Result<Response> {
    let xml = match cache::get::<String>(CACHE_KEY).await? {
        Some(xml) => xml,
        None => {
            let xml = render(&laravel::config().app.url);
            cache::put(CACHE_KEY, &xml, Duration::from_secs(24 * 3600)).await?;
            xml
        }
    };

    Ok(([("content-type", "application/xml")], xml).into_response())
}

fn render(base_url: &str) -> String {
    let base_url = base_url.trim_end_matches('/');
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for language in locales::supported_routes() {
        for (path, changefreq, priority) in PAGES {
            xml.push_str(&format!(
                "  <url>\n    <loc>{base_url}/{language}{path}</loc>\n    <changefreq>{changefreq}</changefreq>\n    <priority>{priority}</priority>\n  </url>\n"
            ));
        }
    }
    xml.push_str("</urlset>");

    xml
}
