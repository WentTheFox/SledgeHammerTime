use laravel::console::{Console, command};

use crate::support::github;

/// Refresh the contributor credits, and the login and name of every linked GitHub account
#[command("github:refresh-users")]
async fn refresh_users(console: &mut Console) -> laravel::Result<()> {
    let refreshed = github::refresh_linked_accounts().await?;
    console.info(format!("Refreshed {refreshed} GitHub accounts"));
    let contributors = github::refresh_contributors().await?;
    console.info(format!("Found {contributors} contributors"));

    Ok(())
}
