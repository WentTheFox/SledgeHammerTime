use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "bot_command_options" add column "total_uses" integer null"#).statement().await?;

    Ok(())
}
