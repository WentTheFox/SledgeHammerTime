use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"delete from "webhook_deliveries" where "occurred_at" = '2026-09-18 00:38:29+00' and "avg_duration_ms" = '1' and "p95_duration_ms" = '1' and "request_count" = '1' and "error_count" = '0'"#).statement().await?;
    tx.query(r#"update "webhook_deliveries" set "occurred_at" = occurred_at + interval '2 hours' where "occurred_at" < '2026-09-18 00:47:00+00'"#).statement().await?;

    Ok(())
}
