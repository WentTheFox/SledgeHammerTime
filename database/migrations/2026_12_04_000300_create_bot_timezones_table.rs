use laravel::db::AnyTransaction;

/// The time zone names the bot knows, which people may choose in their settings
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("bot_timezones", |table| {
            table.uuid("id").primary();
            table.string("name").length(64).unique();
        })
        .await
}
