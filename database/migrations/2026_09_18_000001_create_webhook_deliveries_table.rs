use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create table "webhook_deliveries" ("id" uuid not null default gen_random_uuid(), "occurred_at" timestamp(0) with time zone not null, "request_count" integer not null default '1', "error_count" integer not null default '0', "avg_duration_ms" decimal(10, 2) not null, "p95_duration_ms" decimal(10, 2) not null)"#).statement().await?;
    tx.query(r#"create index "webhook_deliveries_occurred_at_index" on "webhook_deliveries" ("occurred_at")"#).statement().await?;
    tx.query(r#"alter table "webhook_deliveries" add primary key ("id")"#).statement().await?;

    Ok(())
}
