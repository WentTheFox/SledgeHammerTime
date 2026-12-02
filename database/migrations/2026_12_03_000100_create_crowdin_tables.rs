use laravel::db::AnyTransaction;

/// What the sidebar credits and the language progress bars show, which `crowdin:fetch-translators` imports from Crowdin
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("crowdin_users", |table| {
            table.big_integer("id").primary();
            table.string("username");
            table.string("full_name").nullable();
            table.string("avatar_url").nullable();
            table.foreign_id("user_id").nullable().constrained().cascade_on_delete();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("translators", |table| {
            table.id();
            table.big_integer("project_id");
            table.big_integer("crowdin_user_id").index();
            table.string("language_code").length(10);
            table.integer("translated").default(0);
            table.integer("approved").default(0);
            table.integer("voted").default(0);
            table.timestamps();

            table.unique(["project_id", "crowdin_user_id", "language_code"]);
        })
        .await?;

    tx.schema()
        .create("translation_progress", |table| {
            table.id();
            table.big_integer("project_id");
            table.string("language_code").length(10);
            table.integer("translation").default(0);
            table.integer("approval").default(0);
            table.timestamps();

            table.unique(["project_id", "language_code"]);
        })
        .await
}
