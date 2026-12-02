use laravel::config::Section;
use laravel::console::{Console, command};

use crate::config::services::Crowdin;
use crate::support::crowdin;

/// Fetch the translators and each language's progress from Crowdin...
#[command("crowdin:fetch-translators")]
async fn fetch_translators(console: &mut Console, config: Section<Crowdin>) -> laravel::Result<()> {
    console.info("Fetching Crowdin translators…");

    let result = crowdin::import(&config).await?;

    console.info(format!(
        "Stored {} translators and the progress of {} languages",
        result.translators, result.languages
    ));

    Ok(())
}
