use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create table "bot_command_translations" ("id" uuid not null, "command_id" bigint not null, "option_id" uuid null, "locale" varchar(10) not null, "field" varchar(50) not null, "value" varchar(255) not null)"#).statement().await?;
    tx.query(r#"alter table "bot_command_translations" add constraint "bot_command_translations_command_id_foreign" foreign key ("command_id") references "bot_commands" ("id") on delete cascade on update cascade"#).statement().await?;
    tx.query(r#"alter table "bot_command_translations" add constraint "bot_command_translations_option_id_foreign" foreign key ("option_id") references "bot_command_options" ("id") on delete cascade on update cascade"#).statement().await?;
    tx.query(r#"create index "bot_command_translations_locale_field_index" on "bot_command_translations" ("locale", "field")"#).statement().await?;
    tx.query(r#"alter table "bot_command_translations" add primary key ("id")"#).statement().await?;

    Ok(())
}
