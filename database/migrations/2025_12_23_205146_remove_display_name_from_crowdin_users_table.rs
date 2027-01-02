use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "crowdin_users" drop column "display_name""#).statement().await?;

    Ok(())
}
