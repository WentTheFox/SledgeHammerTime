use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "users" add column "horizon_access" boolean not null default '0'"#).statement().await?;

    Ok(())
}
