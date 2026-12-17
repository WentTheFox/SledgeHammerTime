use laravel::console::{Console, command};

use crate::support::page_cache;

/// Clear the cached language pages of every language and theme
#[command("page-cache:clear")]
async fn clear(console: &mut Console) -> laravel::Result<()> {
    let cleared = page_cache::clear().await?;
    console.info(format!("Cleared {cleared} cached pages."));

    Ok(())
}
