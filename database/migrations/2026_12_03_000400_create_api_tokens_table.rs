use laravel::db::AnyTransaction;

/// Programs such as the Discord bot call the API with a token, and a few people may review credit changes
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.boolean("horizon_access").default(false);
        })
        .await?;

    tx.schema()
        .create("api_tokens", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("token_hash").length(64).unique();
            table.jsonb("abilities");
            table.timestamp("last_used_at").nullable();
            table.timestamps();
        })
        .await
}
