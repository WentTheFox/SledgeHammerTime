use laravel::db::AnyTransaction;

/// How often each page was opened in each language on each day, with the visits of crawlers kept apart
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("page_views", |table| {
            table.uuid("id").primary();
            table.string("route_name").nullable();
            table.string("locale").nullable();
            table.big_integer("amount").default(1);
            table.date("date");
            table.boolean("is_crawler").default(false);

            table.index(["date", "locale", "route_name"]);
        })
        .await
}
