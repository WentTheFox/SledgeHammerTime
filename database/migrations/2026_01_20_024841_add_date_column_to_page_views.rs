use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "page_views" add column "date" date null default date(now())"#).statement().await?;
    tx.query(r#"drop index "page_views_created_at_locale_route_name_index""#).statement().await?;
    tx.query(r#"create index "page_views_date_locale_route_name_index" on "page_views" ("date", "locale", "route_name")"#).statement().await?;
    tx.query(r#"update "page_views" set "date" = date(created_at)"#).statement().await?;

    Ok(())
}
