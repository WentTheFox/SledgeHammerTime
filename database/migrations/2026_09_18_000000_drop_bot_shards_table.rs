use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"drop table if exists "bot_shards""#).statement().await?;

    Ok(())
}
