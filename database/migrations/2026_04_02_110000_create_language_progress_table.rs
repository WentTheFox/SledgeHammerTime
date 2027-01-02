use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create table "translation_progress" ("id" uuid not null, "project_id" bigint not null, "language_code" varchar(10) not null, "translation" smallint not null default '0', "approval" smallint not null default '0', "created_at" timestamp(0) without time zone null, "updated_at" timestamp(0) without time zone null)"#).statement().await?;
    tx.query(r#"alter table "translation_progress" add constraint "translation_progress_project_id_language_code_unique" unique ("project_id", "language_code")"#).statement().await?;
    tx.query(r#"alter table "translation_progress" add primary key ("id")"#).statement().await?;

    Ok(())
}
