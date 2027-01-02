use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "translation_credit_overrides" rename column "displayName" to "display_name""#).statement().await?;
    tx.query(r#"alter table "translation_credit_overrides" rename column "avatarUrl" to "avatar_url""#).statement().await?;
    tx.query(r#"alter table "translation_credit_override_proposals" rename column "displayName" to "display_name""#).statement().await?;
    tx.query(r#"alter table "translation_credit_override_proposals" rename column "avatarUrl" to "avatar_url""#).statement().await?;

    Ok(())
}
