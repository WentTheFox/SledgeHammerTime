use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create table "telemetry_usage" ("id" uuid not null default gen_random_uuid(), "source_type" varchar(255) not null, "source_id" varchar(255) not null, "date" date not null, "value" integer not null)"#).statement().await?;
    tx.query(r#"alter table "telemetry_usage" add constraint "telemetry_usage_source_id_source_type_date_unique" unique ("source_id", "source_type", "date")"#).statement().await?;
    tx.query(r#"alter table "telemetry_usage" add primary key ("id")"#).statement().await?;

    Ok(())
}
