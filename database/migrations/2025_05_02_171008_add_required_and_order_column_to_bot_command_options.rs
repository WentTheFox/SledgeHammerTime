use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "bot_command_options" add column "required" boolean not null default '0'"#).statement().await?;
    tx.query(r#"alter table "bot_command_options" add column "order" integer null"#).statement().await?;

    Ok(())
}
