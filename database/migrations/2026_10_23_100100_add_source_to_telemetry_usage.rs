use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "telemetry_usage" add column "source" varchar(16) not null default 'discord-bot'"#).statement().await?;
    tx.query(r#"alter table "telemetry_usage" add constraint "telemetry_usage_source_id_source_type_date_source_unique" unique ("source_id", "source_type", "date", "source")"#).statement().await?;
    tx.query(r#"alter table "telemetry_usage" drop constraint "telemetry_usage_source_id_source_type_date_unique""#).statement().await?;

    Ok(())
}
