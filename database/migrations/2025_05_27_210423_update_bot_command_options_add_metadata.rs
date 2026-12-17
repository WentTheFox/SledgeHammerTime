use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "bot_command_options" add column "min_value" float(53) null"#).statement().await?;
    tx.query(r#"alter table "bot_command_options" add column "max_value" float(53) null"#).statement().await?;
    tx.query(r#"alter table "bot_command_options" add column "min_length" integer null"#).statement().await?;
    tx.query(r#"alter table "bot_command_options" add column "max_length" integer null"#).statement().await?;

    Ok(())
}
