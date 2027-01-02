use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "bot_commands" add column "deleted_at" timestamp(0) with time zone null"#).statement().await?;
    tx.query(r#"alter table "bot_command_options" add column "deleted_at" timestamp(0) with time zone null"#).statement().await?;

    Ok(())
}
