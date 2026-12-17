use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"drop table "translation_credit_override_proposals""#).statement().await?;
    tx.query(r#"drop table "translation_credit_overrides""#).statement().await?;
    tx.query(r#"create table "translation_credit_overrides" ("id" uuid not null, "crowdin_user_id" bigint not null, "language_code" varchar(10) not null, "created_by" uuid not null, "approved_by" uuid null, "approved_at" timestamp(0) with time zone null, "display_name" varchar(255) null, "avatar_url" varchar(255) null, "url" varchar(255) null, "hide" boolean not null default '0', "created_at" timestamp(0) without time zone null, "updated_at" timestamp(0) without time zone null)"#).statement().await?;
    tx.query(r#"alter table "translation_credit_overrides" add constraint "translation_credit_overrides_crowdin_user_id_foreign" foreign key ("crowdin_user_id") references "crowdin_users" ("id") on delete cascade"#).statement().await?;
    tx.query(r#"alter table "translation_credit_overrides" add constraint "translation_credit_overrides_crowdin_user_id_language_code_unique" unique ("crowdin_user_id", "language_code")"#).statement().await?;
    tx.query(r#"alter table "translation_credit_overrides" add constraint "translation_credit_overrides_created_by_foreign" foreign key ("created_by") references "users" ("id") on delete cascade"#).statement().await?;
    tx.query(r#"alter table "translation_credit_overrides" add constraint "translation_credit_overrides_approved_by_foreign" foreign key ("approved_by") references "users" ("id") on delete set null"#).statement().await?;
    tx.query(r#"alter table "translation_credit_overrides" add primary key ("id")"#).statement().await?;
    tx.query(r#"create table "translation_credit_override_proposals" ("id" uuid not null, "crowdin_user_id" bigint not null, "language_code" varchar(10) not null, "proposed_by" uuid not null, "rejected_by" uuid null, "rejected_at" timestamp(0) without time zone null, "display_name" varchar(255) null, "avatar_url" varchar(255) null, "url" varchar(255) null, "created_at" timestamp(0) without time zone null, "updated_at" timestamp(0) without time zone null)"#).statement().await?;
    tx.query(r#"alter table "translation_credit_override_proposals" add constraint "translation_credit_override_proposals_crowdin_user_id_foreign" foreign key ("crowdin_user_id") references "crowdin_users" ("id") on delete cascade"#).statement().await?;
    tx.query(r#"alter table "translation_credit_override_proposals" add constraint "translation_credit_override_proposals_crowdin_user_id_language_code_unique" unique ("crowdin_user_id", "language_code")"#).statement().await?;
    tx.query(r#"alter table "translation_credit_override_proposals" add constraint "translation_credit_override_proposals_proposed_by_foreign" foreign key ("proposed_by") references "users" ("id") on delete cascade"#).statement().await?;
    tx.query(r#"alter table "translation_credit_override_proposals" add constraint "translation_credit_override_proposals_rejected_by_foreign" foreign key ("rejected_by") references "users" ("id") on delete set null"#).statement().await?;
    tx.query(r#"alter table "translation_credit_override_proposals" add primary key ("id")"#).statement().await?;

    Ok(())
}
