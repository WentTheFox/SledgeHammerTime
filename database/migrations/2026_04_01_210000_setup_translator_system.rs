use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "crowdin_users" alter column "user_id" type uuid, alter column "user_id" drop not null, alter column "user_id" drop default, alter column "user_id" drop identity if exists"#).statement().await?;
    tx.query(r#"comment on column "crowdin_users"."user_id" is NULL"#).statement().await?;
    tx.query(r#"create table "translators" ("id" uuid not null, "project_id" bigint not null, "crowdin_user_id" bigint not null, "language_code" varchar(10) not null, "translated" integer not null default '0', "approved" integer not null default '0', "voted" integer not null default '0', "created_at" timestamp(0) without time zone null, "updated_at" timestamp(0) without time zone null)"#).statement().await?;
    tx.query(r#"alter table "translators" add constraint "translators_crowdin_user_id_foreign" foreign key ("crowdin_user_id") references "crowdin_users" ("id")"#).statement().await?;
    tx.query(r#"alter table "translators" add constraint "translators_project_id_crowdin_user_id_language_code_unique" unique ("project_id", "crowdin_user_id", "language_code")"#).statement().await?;
    tx.query(r#"create index "translators_translated_index" on "translators" ("translated")"#).statement().await?;
    tx.query(r#"alter table "translators" add primary key ("id")"#).statement().await?;

    Ok(())
}
