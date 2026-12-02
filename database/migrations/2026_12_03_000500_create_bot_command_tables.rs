use laravel::db::AnyTransaction;

/// What the Discord app can do, as the app reports it: the commands with their options and choices, and their translations
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("bot_commands", |table| {
            table.big_integer("id").primary();
            table.string("name").length(32).unique();
            table.string("description").length(100).nullable();
            table.integer("type");
            table.integer("total_executions").nullable();
            table.timestamps();
            table.timestamp("deleted_at").nullable();
        })
        .await?;

    tx.schema()
        .create("bot_command_options", |table| {
            table.uuid("id").primary();
            table.foreign_id("bot_command_id").references("bot_commands").cascade_on_delete();
            table.string("name").length(32);
            table.string("description").length(100).nullable();
            table.integer("type");
            table.boolean("required").default(false);
            table.integer("order").nullable();
            table.double("min_value").nullable();
            table.double("max_value").nullable();
            table.integer("min_length").nullable();
            table.integer("max_length").nullable();
            table.integer("total_uses").nullable();
            table.timestamps();
            table.timestamp("deleted_at").nullable();

            table.unique(["bot_command_id", "name", "type"]);
        })
        .await?;

    tx.schema()
        .create("bot_command_option_choices", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("bot_command_option_id").references("bot_command_options").cascade_on_delete();
            table.jsonb("value");
            table.string("name").length(100);

            table.unique(["bot_command_option_id", "value"]);
        })
        .await?;

    tx.schema()
        .create("bot_command_translations", |table| {
            table.uuid("id").primary();
            table.foreign_id("command_id").references("bot_commands").cascade_on_delete();
            table.foreign_uuid("option_id").nullable().references("bot_command_options").cascade_on_delete();
            table.foreign_uuid("choice_id").nullable().references("bot_command_option_choices").cascade_on_delete();
            table.string("locale").length(10);
            table.string("field").length(50);
            table.string("value");

            table.index(["command_id", "option_id", "choice_id"]);
            table.index(["locale", "field"]);
        })
        .await
}
