use laravel::db::AnyTransaction;

/// The bot's settings of each Discord user, one row per setting that differs from its default
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("settings", |table| {
            table.id();
            table.string("setting").length(64);
            table.jsonb("value");
            table.big_integer("discord_user_id").index();
            table.timestamps();

            table.unique(["setting", "discord_user_id"]);
        })
        .await
}
