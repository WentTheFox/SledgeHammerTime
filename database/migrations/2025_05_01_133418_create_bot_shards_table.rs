use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create table "bot_shards" ("id" integer not null, "server_count" bigint not null default '0', "member_count" bigint null, "started_at" timestamp(0) with time zone not null, "created_at" timestamp(0) with time zone null, "updated_at" timestamp(0) with time zone null)"#).statement().await?;

    Ok(())
}
