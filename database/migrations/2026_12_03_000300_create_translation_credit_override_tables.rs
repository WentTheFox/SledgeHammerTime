use laravel::db::AnyTransaction;

/// What a translator wants shown in the credits of a language instead of their Crowdin profile, and the changes waiting for review
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("translation_credit_overrides", |table| {
            table.id();
            table.foreign_id("crowdin_user_id").references("crowdin_users").cascade_on_delete();
            table.string("language_code").length(10);
            table.foreign_id("created_by").references("users").cascade_on_delete();
            table.foreign_id("approved_by").nullable().references("users").null_on_delete();
            table.timestamp("approved_at").nullable();
            table.string("display_name").nullable();
            table.string("avatar_url").nullable();
            table.string("url").nullable();
            table.boolean("hide").default(false);
            table.timestamps();

            table.unique(["crowdin_user_id", "language_code"]);
        })
        .await?;

    tx.schema()
        .create("translation_credit_override_proposals", |table| {
            table.uuid("id").primary();
            table.foreign_id("crowdin_user_id").references("crowdin_users").cascade_on_delete();
            table.string("language_code").length(10);
            table.foreign_id("proposed_by").references("users").cascade_on_delete();
            table.foreign_id("rejected_by").nullable().references("users").null_on_delete();
            table.timestamp("rejected_at").nullable();
            table.string("display_name").nullable();
            table.string("avatar_url").nullable();
            table.string("url").nullable();
            table.timestamps();

            table.unique(["crowdin_user_id", "language_code"]);
        })
        .await
}
