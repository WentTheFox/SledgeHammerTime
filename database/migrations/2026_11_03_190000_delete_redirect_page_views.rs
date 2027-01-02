use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"delete from "page_views" where "route_name" in ('login', 'root')"#).statement().await?;

    Ok(())
}
