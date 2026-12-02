use laravel::db::AnyTransaction;

/// People log in with Discord only, so an account has neither a password nor necessarily an email address, and one account
/// can link several Discord users.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("email").nullable().change();
            table.string("password").nullable().change();
            table.jsonb("hidden_formats").nullable();
        })
        .await?;

    tx.schema()
        .create("discord_users", |table| {
            table.big_integer("id").primary();
            table.string("name").length(32);
            table.string("discriminator").length(4);
            table.string("display_name").nullable();
            table.string("avatar").length(64).nullable();
            table.foreign_id("user_id").nullable().constrained().cascade_on_delete();
            table.timestamps();
        })
        .await
}
