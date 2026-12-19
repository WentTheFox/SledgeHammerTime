use laravel::console::{Console, command};
use laravel::db;

const DAYS_KEPT: i32 = 90;

/// Rebuilds the daily usage of the last days and the running totals from the raw rows...
#[command("telemetry:calculate-usage")]
async fn calculate_usage(console: &mut Console) -> laravel::Result<()> {
    db::transaction(async |_| {
        db::query!("DELETE FROM telemetry_usage").delete().await?;

        db::query!(
            "INSERT INTO telemetry_usage (id, source_type, source_id, source, date, value)
             SELECT gen_random_uuid(), 'App\\Models\\BotCommand', bot_command_id::varchar, source, (created_at AT TIME ZONE 'UTC')::date, COUNT(*)
             FROM telemetry_command_executions
             WHERE created_at >= NOW() - make_interval(days => {DAYS_KEPT})
             GROUP BY 2, 3, 4, 5"
        )
        .insert()
        .await?;

        db::query!(
            "INSERT INTO telemetry_usage (id, source_type, source_id, source, date, value)
             SELECT gen_random_uuid(), 'App\\Models\\BotCommandOption', bot_command_option_id::varchar, source, (created_at AT TIME ZONE 'UTC')::date, COUNT(*)
             FROM telemetry_command_option_uses
             WHERE created_at >= NOW() - make_interval(days => {DAYS_KEPT})
             GROUP BY 2, 3, 4, 5"
        )
        .insert()
        .await?;

        db::query!(
            "UPDATE bot_commands SET total_executions = totals.total
             FROM (SELECT bot_command_id, COUNT(*) AS total FROM telemetry_command_executions GROUP BY 1) AS totals
             WHERE bot_commands.id = totals.bot_command_id"
        )
        .update()
        .await?;

        db::query!(
            "UPDATE bot_command_options SET total_uses = totals.total
             FROM (SELECT bot_command_option_id, COUNT(*) AS total FROM telemetry_command_option_uses GROUP BY 1) AS totals
             WHERE bot_command_options.id = totals.bot_command_option_id"
        )
        .update()
        .await?;

        Ok(())
    })
    .await?;

    console.info("Rebuilt the telemetry usage");

    Ok(())
}
