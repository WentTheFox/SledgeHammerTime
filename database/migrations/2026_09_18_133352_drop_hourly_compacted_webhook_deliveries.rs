use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"delete from "webhook_deliveries" where "request_count" > '1'"#).statement().await?;

    Ok(())
}
