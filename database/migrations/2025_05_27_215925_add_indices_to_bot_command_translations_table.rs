use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create index "bot_command_translations_command_id_option_id_choice_id_index" on "bot_command_translations" ("command_id", "option_id", "choice_id")"#).statement().await?;

    Ok(())
}
