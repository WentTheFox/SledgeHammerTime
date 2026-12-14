use laravel::console::{Console, command};

use crate::support::api_keys::{self, EXPIRED_KEY_RETENTION_HOURS};

/// Delete the API keys that expired a while ago, until then they are listed as expired and can be rotated
#[command("api-keys:prune-expired")]
async fn prune_expired(
    console: &mut Console,
    /// How long after expiring a key is kept
    #[arg(long, default_value_t = EXPIRED_KEY_RETENTION_HOURS)]
    hours: i64,
) -> laravel::Result<()> {
    let pruned = api_keys::prune_expired(hours).await?;

    console.info(format!("Pruned {pruned} expired API keys"));

    Ok(())
}
