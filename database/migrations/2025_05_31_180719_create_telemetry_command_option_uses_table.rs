use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create table "telemetry_command_option_uses" ("id" uuid not null, "bot_command_option_id" uuid not null, "created_at" timestamp(0) with time zone null)"#).statement().await?;
    tx.query(r#"alter table "telemetry_command_option_uses" add constraint "telemetry_command_option_uses_bot_command_option_id_foreign" foreign key ("bot_command_option_id") references "bot_command_options" ("id") on delete cascade on update cascade"#).statement().await?;
    tx.query(r#"alter table "telemetry_command_option_uses" add primary key ("id")"#).statement().await?;

    Ok(())
}
