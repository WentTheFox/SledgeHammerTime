use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "translation_credit_overrides" add column "crowdin_user_id" bigint not null"#).statement().await?;
    tx.query(r#"alter table "translation_credit_overrides" add column "language_code" varchar(10) not null"#).statement().await?;
    tx.query(r#"alter table "translation_credit_overrides" add constraint "translation_credit_overrides_crowdin_user_id_foreign" foreign key ("crowdin_user_id") references "crowdin_users" ("id") on delete cascade"#).statement().await?;
    tx.query(r#"alter table "translation_credit_overrides" add constraint "translation_credit_overrides_crowdin_user_id_language_code_unique" unique ("crowdin_user_id", "language_code")"#).statement().await?;
    tx.query(r#"alter table "translation_credit_override_proposals" add column "crowdin_user_id" bigint not null"#).statement().await?;
    tx.query(r#"alter table "translation_credit_override_proposals" add column "language_code" varchar(10) not null"#).statement().await?;
    tx.query(r#"alter table "translation_credit_override_proposals" add constraint "translation_credit_override_proposals_crowdin_user_id_foreign" foreign key ("crowdin_user_id") references "crowdin_users" ("id") on delete cascade"#).statement().await?;
    tx.query(r#"alter table "translation_credit_override_proposals" add constraint "translation_credit_override_proposals_crowdin_user_id_language_code_unique" unique ("crowdin_user_id", "language_code")"#).statement().await?;

    Ok(())
}
