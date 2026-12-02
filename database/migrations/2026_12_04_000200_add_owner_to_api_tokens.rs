use laravel::db::AnyTransaction;

/// A key people create for themselves belongs to one of their Discord accounts, and may expire
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("api_tokens", |table| {
            table.big_integer("discord_user_id").nullable().index();
            table.timestamp("expires_at").nullable();
        })
        .await
}
