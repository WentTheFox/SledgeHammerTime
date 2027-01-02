use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create table "bot_commands" ("id" bigint not null, "name" varchar(32) not null, "description" varchar(100) null, "type" integer not null, "created_at" timestamp(0) with time zone null, "updated_at" timestamp(0) with time zone null)"#).statement().await?;
    tx.query(r#"alter table "bot_commands" add primary key ("id")"#).statement().await?;
    tx.query(r#"alter table "bot_commands" add constraint "bot_commands_name_unique" unique ("name")"#).statement().await?;

    Ok(())
}
