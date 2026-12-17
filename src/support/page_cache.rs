use laravel::cache;

use crate::config::page_cache::PageCache;
use crate::config::site::Site;
use crate::support::locales;

const THEMES: [&str; 3] = ["system", "light", "dark"];

/// Drops the cached language pages of every language and theme, and says how many there were
pub async fn clear() -> laravel::Result<usize> {
    let config = laravel::config();
    let build = config.section::<Site>().build.clone();
    let version = config.section::<PageCache>().version;
    let mut cleared = 0;

    for (_, locale) in locales::routes() {
        for theme in THEMES {
            if cache::forget(&format!("page-html-{build}-{locale}-{theme}-v{version}")).await? {
                cleared += 1;
            }
        }
    }

    Ok(cleared)
}
