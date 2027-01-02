use laravel::queue::{Queueable, job};

use crate::support::{crowdin, discord};

/// Asks Discord for the current name and avatar of an account
#[derive(Queueable)]
pub struct RefreshDiscordUserInfo {
    pub discord_user_id: i64,
}

#[job]
impl RefreshDiscordUserInfo {
    async fn handle(self) -> laravel::Result<()> {
        discord::refresh_user_info(self.discord_user_id).await.map(|_| ())
    }
}

/// Asks Crowdin for the current name and avatar of a project member
#[derive(Queueable)]
pub struct RefreshCrowdinUserInfo {
    pub crowdin_user_id: i64,
}

#[job]
impl RefreshCrowdinUserInfo {
    async fn handle(self) -> laravel::Result<()> {
        crowdin::refresh_user_info(self.crowdin_user_id).await.map(|_| ())
    }
}
