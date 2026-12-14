use laravel::db::AnyTransaction;

/// The OAuth token a Discord or Crowdin account was linked with, encrypted, so it can be revoked with the provider when the account is
/// unlinked or deleted. Its own column: databases that came from the PHP app hold tokens in Laravel's encryption format in other columns,
/// which are left alone.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    for table in ["discord_users", "crowdin_users"] {
        tx.schema()
            .alter(table, |table| {
                table.text("oauth_token").nullable();
            })
            .await?;
    }

    Ok(())
}
