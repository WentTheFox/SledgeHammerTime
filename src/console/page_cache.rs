use laravel::cache;
use laravel::console::{Console, command};

use crate::config::page_cache::PageCache;
use crate::config::site::Site;
use crate::support::locales;

const THEMES: [&str; 3] = ["system", "light", "dark"];

/// Clear the cached language pages of every language and theme
#[command("page-cache:clear")]
async fn clear(console: &mut Console) -> laravel::Result<()> {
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

    console.info(format!("Cleared {cleared} cached pages."));

    Ok(())
}
