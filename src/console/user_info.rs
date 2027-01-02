use laravel::console::{Console, command};

use crate::jobs::refresh_user_info::{RefreshCrowdinUserInfo, RefreshDiscordUserInfo};
use crate::support::{crowdin, discord};

/// Refresh the name and avatar of a "discord" or "crowdin" account from the service itself
#[command("user-info:refresh")]
async fn refresh(
    console: &mut Console,
    /// The account's ID at the service
    id: i64,
    provider: String,
    /// Have a queue worker do it
    #[arg(long)]
    queue: bool,
) -> laravel::Result<u8> {
    match (provider.as_str(), queue) {
        ("discord", true) => {
            RefreshDiscordUserInfo { discord_user_id: id }.dispatch().await?;
        }
        ("discord", false) => {
            discord::refresh_user_info(id).await?;
        }
        ("crowdin", true) => {
            RefreshCrowdinUserInfo { crowdin_user_id: id }.dispatch().await?;
        }
        ("crowdin", false) => {
            crowdin::refresh_user_info(id).await?;
        }
        _ => {
            console.error(format!("Unsupported provider {provider}"));

            return Ok(1);
        }
    }

    Ok(0)
}
