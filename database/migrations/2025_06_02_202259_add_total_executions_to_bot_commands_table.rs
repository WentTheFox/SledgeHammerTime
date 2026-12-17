use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "bot_commands" add column "total_executions" integer null"#).statement().await?;

    Ok(())
}
