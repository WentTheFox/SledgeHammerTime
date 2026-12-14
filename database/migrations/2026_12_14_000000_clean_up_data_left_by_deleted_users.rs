use laravel::db::AnyTransaction;

/// The PHP app removed only the users row when an account was deleted, which left Discord accounts that still pointed at the missing
/// user with their bot settings and OAuth tokens. This removes what those deletions left, the way deleting an account does now. Only
/// rows whose user no longer exists are touched. The tokens only exist in databases that came from the PHP app, and cannot be revoked
/// with Discord from here, so they are cleared locally.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "DELETE FROM settings WHERE discord_user_id IN (
             SELECT id FROM discord_users
             WHERE user_id IS NOT NULL AND NOT EXISTS (SELECT 1 FROM users WHERE users.id = discord_users.user_id)
         )",
    )
    .statement()
    .await?;

    tx.query(
        "DO $$
         BEGIN
             IF EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'discord_users' AND column_name = 'access_token') THEN
                 UPDATE discord_users
                 SET access_token = NULL, refresh_token = NULL, scopes = NULL, token_expires = NULL
                 WHERE user_id IS NOT NULL AND NOT EXISTS (SELECT 1 FROM users WHERE users.id = discord_users.user_id);
             END IF;
         END $$",
    )
    .statement()
    .await?;

    tx.query(
        "UPDATE discord_users SET user_id = NULL
         WHERE user_id IS NOT NULL AND NOT EXISTS (SELECT 1 FROM users WHERE users.id = discord_users.user_id)",
    )
    .statement()
    .await?;

    Ok(())
}
