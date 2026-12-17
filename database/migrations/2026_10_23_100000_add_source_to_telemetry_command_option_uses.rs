use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "telemetry_command_option_uses" add column "source" varchar(16) not null default 'discord-bot'"#).statement().await?;

    Ok(())
}
