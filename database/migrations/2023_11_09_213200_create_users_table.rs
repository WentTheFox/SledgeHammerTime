use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create table "users" ("id" uuid not null default gen_random_uuid(), "name" varchar(50) not null, "created_at" timestamp(0) with time zone null, "updated_at" timestamp(0) with time zone null)"#).statement().await?;
    tx.query(r#"alter table "users" add primary key ("id")"#).statement().await?;

    Ok(())
}
