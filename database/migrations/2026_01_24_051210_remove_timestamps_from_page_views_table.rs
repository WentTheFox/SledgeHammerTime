use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "page_views" drop column "created_at", drop column "updated_at""#).statement().await?;

    Ok(())
}
