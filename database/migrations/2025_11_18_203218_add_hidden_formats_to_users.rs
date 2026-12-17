use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "users" add column "hidden_formats" jsonb null"#).statement().await?;

    Ok(())
}
