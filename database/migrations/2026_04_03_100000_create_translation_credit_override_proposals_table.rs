use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create table "translation_credit_override_proposals" ("id" uuid not null, "translator_id" uuid not null, "proposed_by" uuid not null, "displayName" varchar(255) null, "avatarUrl" varchar(255) null, "url" varchar(255) null, "hide" boolean not null default '0', "created_at" timestamp(0) without time zone null, "updated_at" timestamp(0) without time zone null)"#).statement().await?;
    tx.query(r#"alter table "translation_credit_override_proposals" add constraint "translation_credit_override_proposals_translator_id_foreign" foreign key ("translator_id") references "translators" ("id") on delete cascade"#).statement().await?;
    tx.query(r#"alter table "translation_credit_override_proposals" add constraint "translation_credit_override_proposals_proposed_by_foreign" foreign key ("proposed_by") references "users" ("id") on delete cascade"#).statement().await?;
    tx.query(r#"alter table "translation_credit_override_proposals" add primary key ("id")"#).statement().await?;
    tx.query(r#"alter table "translation_credit_override_proposals" add constraint "translation_credit_override_proposals_translator_id_unique" unique ("translator_id")"#).statement().await?;

    Ok(())
}
