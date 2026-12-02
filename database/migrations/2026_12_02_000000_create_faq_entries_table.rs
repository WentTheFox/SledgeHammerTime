use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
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
