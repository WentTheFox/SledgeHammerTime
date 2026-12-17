use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "translation_credit_override_proposals" add column "rejected_by" uuid null"#).statement().await?;
    tx.query(r#"alter table "translation_credit_override_proposals" add constraint "translation_credit_override_proposals_rejected_by_foreign" foreign key ("rejected_by") references "users" ("id") on delete set null"#).statement().await?;
    tx.query(r#"alter table "translation_credit_override_proposals" add column "rejected_at" timestamp(0) without time zone null"#).statement().await?;

    Ok(())
}
