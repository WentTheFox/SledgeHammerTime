use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create table "translation_credit_overrides" ("id" uuid not null, "translator_id" uuid not null, "created_by" uuid not null, "approved_by" uuid null, "displayName" varchar(255) null, "avatarUrl" varchar(255) null, "url" varchar(255) null, "hide" boolean not null default '0', "created_at" timestamp(0) without time zone null, "updated_at" timestamp(0) without time zone null)"#).statement().await?;
    tx.query(r#"alter table "translation_credit_overrides" add constraint "translation_credit_overrides_translator_id_foreign" foreign key ("translator_id") references "translators" ("id") on delete cascade"#).statement().await?;
    tx.query(r#"alter table "translation_credit_overrides" add constraint "translation_credit_overrides_created_by_foreign" foreign key ("created_by") references "users" ("id") on delete cascade"#).statement().await?;
    tx.query(r#"alter table "translation_credit_overrides" add constraint "translation_credit_overrides_approved_by_foreign" foreign key ("approved_by") references "users" ("id") on delete set null"#).statement().await?;
    tx.query(r#"alter table "translation_credit_overrides" add primary key ("id")"#).statement().await?;

    Ok(())
}
