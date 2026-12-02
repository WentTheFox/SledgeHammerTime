use laravel::db::AnyTransaction;

/// How much the Discord app is used, by day, and how long it takes to answer Discord's webhook calls
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("telemetry_usage", |table| {
            table.uuid("id").primary();
            table.string("source_type");
            table.string("source_id");
            table.string("source").length(16).default("discord-bot");
            table.date("date");
            table.integer("value");

            table.unique(["source_id", "source_type", "source", "date"]);
        })
        .await?;

    tx.schema()
        .create("webhook_deliveries", |table| {
            table.uuid("id").primary();
            table.timestamp("occurred_at").index();
            table.integer("request_count").default(1);
            table.integer("error_count").default(0);
            table.double("avg_duration_ms");
            table.double("p95_duration_ms");
        })
        .await
}
