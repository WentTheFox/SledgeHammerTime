use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create table "page_views" ("id" uuid not null default gen_random_uuid(), "route_name" varchar(255) null, "locale" varchar(255) null, "amount" bigint not null default '1', "created_at" timestamp(0) with time zone null, "updated_at" timestamp(0) with time zone null)"#).statement().await?;
    tx.query(r#"create index "page_views_created_at_locale_route_name_index" on "page_views" ("created_at", "locale", "route_name")"#).statement().await?;
    tx.query(r#"alter table "page_views" add primary key ("id")"#).statement().await?;

    Ok(())
}
