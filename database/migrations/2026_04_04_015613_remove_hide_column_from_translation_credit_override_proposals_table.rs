use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "translation_credit_override_proposals" drop column "hide""#).statement().await?;

    Ok(())
}
