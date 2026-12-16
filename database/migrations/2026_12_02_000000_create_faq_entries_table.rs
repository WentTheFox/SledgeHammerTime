use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("faq_entries", |table| {
            table.integer("identifier").primary();
            table.string("topic");
            table.string("source_text").length(2000);
            table.text("converted_html");
            table.timestamps();
        })
        .await
}
