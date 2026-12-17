use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "page_views" add column "is_crawler" boolean not null default '0'"#).statement().await?;

    Ok(())
}
