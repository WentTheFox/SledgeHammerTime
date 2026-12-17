use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create table "github_contributors" ("id" bigint not null, "login" varchar(255) not null, "contributions" bigint not null, "created_at" timestamp(0) with time zone null, "updated_at" timestamp(0) with time zone null)"#).statement().await?;
    tx.query(r#"alter table "github_contributors" add primary key ("id")"#).statement().await?;

    Ok(())
}
