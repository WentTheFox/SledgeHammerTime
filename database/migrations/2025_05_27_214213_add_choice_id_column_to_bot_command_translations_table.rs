use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "bot_command_translations" add column "choice_id" uuid null"#).statement().await?;
    tx.query(r#"alter table "bot_command_translations" add constraint "bot_command_translations_choice_id_foreign" foreign key ("choice_id") references "bot_command_option_choices" ("id") on delete cascade on update cascade"#).statement().await?;

    Ok(())
}
