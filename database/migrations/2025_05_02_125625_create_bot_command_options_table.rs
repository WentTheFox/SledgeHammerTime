use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create table "bot_command_options" ("id" uuid not null, "bot_command_id" bigint not null, "name" varchar(32) not null, "description" varchar(100) null, "type" integer not null, "created_at" timestamp(0) without time zone null, "updated_at" timestamp(0) without time zone null)"#).statement().await?;
    tx.query(r#"alter table "bot_command_options" add constraint "bot_command_options_bot_command_id_foreign" foreign key ("bot_command_id") references "bot_commands" ("id") on delete cascade on update cascade"#).statement().await?;
    tx.query(r#"alter table "bot_command_options" add constraint "bot_command_options_bot_command_id_name_unique" unique ("bot_command_id", "name")"#).statement().await?;
    tx.query(r#"alter table "bot_command_options" add primary key ("id")"#).statement().await?;

    Ok(())
}
