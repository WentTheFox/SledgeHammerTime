use laravel::cache;

use crate::config::page_cache::PageCache;
use crate::config::site::Site;
use crate::support::locales;

const THEMES: [&str; 3] = ["system", "light", "dark"];

/// The public pages the page cache keeps for everyone, by route name
pub const PAGES: [&str; 4] = ["home", "botInfo", "legal", "analytics"];

/// The cached page a request path belongs to, if any. Only pages with a language in their URL are cached, like the PHP app.
pub fn page_route(path: &str) -> Option<&'static str> {
    let path = path.trim_end_matches('/');
    let segment = locales::first_segment(path);
    if !locales::is_route(segment) {
        return None;
    }
    let rest = path.trim_start_matches('/').strip_prefix(segment)?;

    match rest {
        "" => Some("home"),
        "/app" => Some("botInfo"),
        "/legal" => Some("legal"),
        "/analytics" => Some("analytics"),
        _ => None,
    }
}

/// True for the pages that are the same for everyone, which never embed the visitor's user data
pub fn is_static_cached_path(path: &str) -> bool {
    page_route(path).is_some()
}

pub fn key(page: &str, locale: &str, theme: &str) -> String {
    let config = laravel::config();
    let build = config.section::<Site>().build.clone();
    let version = config.section::<PageCache>().version;

    format!("page-html-{build}-{page}-{locale}-{theme}-v{version}")
}

/// Drops the cached copies of one page in every language and theme, and says how many there were
pub async fn forget(page: &str) -> laravel::Result<usize> {
    let mut cleared = 0;

    for (_, locale) in locales::routes() {
        for theme in THEMES {
            if cache::forget(&key(page, locale, theme)).await? {
                cleared += 1;
            }
        }
    }

    Ok(cleared)
}

/// Drops the cached public pages of every language and theme, and says how many there were
pub async fn clear() -> laravel::Result<usize> {
    let mut cleared = 0;
    for page in PAGES {
        cleared += forget(page).await?;
    }

    Ok(cleared)
}
