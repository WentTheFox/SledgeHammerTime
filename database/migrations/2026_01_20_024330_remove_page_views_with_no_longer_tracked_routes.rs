use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"delete from "page_views" where "route_name" in ('app.usage', 'app.ntp', 'app.localUserInfo')"#).statement().await?;

    Ok(())
}
