use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create table "bot_timezones" ("id" uuid not null, "name" varchar(64) not null)"#).statement().await?;
    tx.query(r#"alter table "bot_timezones" add primary key ("id")"#).statement().await?;
    tx.query(r#"create index "bot_timezones_name_index" on "bot_timezones" ("name")"#).statement().await?;

    Ok(())
}
