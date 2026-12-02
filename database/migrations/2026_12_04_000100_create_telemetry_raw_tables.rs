use laravel::db::AnyTransaction;

/// One row for each time a command was run or one of its options used, which the hourly aggregation turns into daily usage
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("telemetry_command_executions", |table| {
            table.uuid("id").primary();
            table.foreign_id("bot_command_id").references("bot_commands").cascade_on_delete();
            table.string("source").length(16).default("discord-bot");
            table.timestamp("created_at");

            table.index(["created_at"]);
        })
        .await?;

    tx.schema()
        .create("telemetry_command_option_uses", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("bot_command_option_id").references("bot_command_options").cascade_on_delete();
            table.string("source").length(16).default("discord-bot");
            table.timestamp("created_at");

            table.index(["created_at"]);
        })
        .await
}
