use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r"DELETE FROM personal_access_tokens
         WHERE tokenable_type = 'App\Models\User'
           AND NOT EXISTS (SELECT 1 FROM users WHERE users.id = personal_access_tokens.tokenable_id)").statement().await?;
    tx.query("DELETE FROM settings
         WHERE discord_user_id IN (
             SELECT id FROM discord_users
             WHERE user_id IS NOT NULL AND NOT EXISTS (SELECT 1 FROM users WHERE users.id = discord_users.user_id)
         )").statement().await?;
    tx.query("UPDATE discord_users
         SET user_id = NULL, access_token = NULL, refresh_token = NULL, scopes = NULL, token_expires = NULL
         WHERE user_id IS NOT NULL AND NOT EXISTS (SELECT 1 FROM users WHERE users.id = discord_users.user_id)").statement().await?;

    Ok(())
}
