use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create table "bot_command_option_choices" ("id" uuid not null, "bot_command_option_id" uuid not null, "value" jsonb not null, "name" varchar(100) not null)"#).statement().await?;
    tx.query(r#"alter table "bot_command_option_choices" add constraint "bot_command_option_choices_bot_command_option_id_foreign" foreign key ("bot_command_option_id") references "bot_command_options" ("id") on delete cascade on update cascade"#).statement().await?;
    tx.query(r#"alter table "bot_command_option_choices" add constraint "bot_command_option_choices_bot_command_option_id_value_unique" unique ("bot_command_option_id", "value")"#).statement().await?;
    tx.query(r#"alter table "bot_command_option_choices" add primary key ("id")"#).statement().await?;
    tx.query(r#"create index "bot_command_option_choices_value_index" on "bot_command_option_choices" ("value")"#).statement().await?;

    Ok(())
}
