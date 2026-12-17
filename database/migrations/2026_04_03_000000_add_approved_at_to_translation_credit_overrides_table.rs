use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "translation_credit_overrides" add column "approved_at" timestamp(0) with time zone null"#).statement().await?;

    Ok(())
}
