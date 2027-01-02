use laravel::console::{Console, command};
use laravel::db;

/// Collapses the single deliveries of every finished 5-minute bucket into one summary row, so the table stays small.
/// The bucket that is still running keeps its individual rows.
#[command("webhooks:compress-deliveries")]
async fn compress_deliveries(console: &mut Console) -> laravel::Result<()> {
    db::transaction(async |_| {
        db::query!(
            "WITH removed AS (
                 DELETE FROM webhook_deliveries
                 WHERE request_count = 1 AND occurred_at < date_bin('5 minutes', now(), timestamptz '2000-01-01')
                 RETURNING occurred_at, error_count, avg_duration_ms
             ), summed AS (
                 SELECT date_bin('5 minutes', occurred_at, timestamptz '2000-01-01') AS bucket,
                        COUNT(*)::int AS request_count,
                        SUM(error_count)::int AS error_count,
                        ROUND(AVG(avg_duration_ms)::numeric, 2)::float8 AS avg_duration_ms,
                        ROUND((percentile_cont(0.95) WITHIN GROUP (ORDER BY avg_duration_ms))::numeric, 2)::float8 AS p95_duration_ms
                 FROM removed GROUP BY 1
             )
             INSERT INTO webhook_deliveries (id, occurred_at, request_count, error_count, avg_duration_ms, p95_duration_ms)
             SELECT gen_random_uuid(), bucket, request_count, error_count, avg_duration_ms, p95_duration_ms FROM summed"
        )
        .insert()
        .await
    })
    .await?;

    console.info("Compressed the finished webhook delivery buckets");

    Ok(())
}
