use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "bot_command_options" drop constraint "bot_command_options_bot_command_id_name_unique""#).statement().await?;

    Ok(())
}
