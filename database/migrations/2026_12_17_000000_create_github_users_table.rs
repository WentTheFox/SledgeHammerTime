use laravel::db::Transaction;

/// GitHub accounts people linked from their profile, which is where the contributor credits get their current name from
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("github_users", |table| {
            table.big_integer("id").primary();
            table.string("login");
            table.string("name").nullable();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.timestamps();
        })
        .await?;

    tx.query(
        "ALTER TABLE github_users
         ALTER COLUMN created_at TYPE timestamptz USING created_at AT TIME ZONE 'UTC',
         ALTER COLUMN updated_at TYPE timestamptz USING updated_at AT TIME ZONE 'UTC'",
    )
    .statement()
    .await?;

    Ok(())
}
