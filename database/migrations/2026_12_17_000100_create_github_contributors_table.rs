use laravel::db::Transaction;

/// Who has commits in the repository, as of the last sync with GitHub
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("github_contributors", |table| {
            table.big_integer("id").primary();
            table.string("login");
            table.big_integer("contributions");
            table.timestamps();
        })
        .await?;

    tx.query(
        "ALTER TABLE github_contributors
         ALTER COLUMN created_at TYPE timestamptz USING created_at AT TIME ZONE 'UTC',
         ALTER COLUMN updated_at TYPE timestamptz USING updated_at AT TIME ZONE 'UTC'",
    )
    .statement()
    .await?;

    Ok(())
}
