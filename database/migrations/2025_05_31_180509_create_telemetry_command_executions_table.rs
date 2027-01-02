use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create table "telemetry_command_executions" ("id" uuid not null, "bot_command_id" bigint not null, "created_at" timestamp(0) with time zone null)"#).statement().await?;
    tx.query(r#"alter table "telemetry_command_executions" add constraint "telemetry_command_executions_bot_command_id_foreign" foreign key ("bot_command_id") references "bot_commands" ("id") on delete cascade on update cascade"#).statement().await?;
    tx.query(r#"alter table "telemetry_command_executions" add primary key ("id")"#).statement().await?;

    Ok(())
}
