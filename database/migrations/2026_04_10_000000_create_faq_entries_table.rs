use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create table "faq_entries" ("identifier" integer not null, "topic" varchar(255) not null, "source_text" varchar(2000) not null, "converted_html" text not null, "created_at" timestamp(0) without time zone null, "updated_at" timestamp(0) without time zone null)"#).statement().await?;
    tx.query(r#"alter table "faq_entries" add primary key ("identifier")"#).statement().await?;

    Ok(())
}
