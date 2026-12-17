use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("DELETE FROM bot_command_translations t
  USING (
    SELECT id, ROW_NUMBER() OVER (
      PARTITION BY command_id, option_id, choice_id, locale, field
      ORDER BY id
    ) AS rn
    FROM bot_command_translations
  ) ranked
  WHERE t.id = ranked.id AND ranked.rn > 1").statement().await?;
    tx.query("ALTER TABLE bot_command_translations ALTER COLUMN id SET DEFAULT gen_random_uuid()").statement().await?;
    tx.query(r#"alter table "bot_command_translations" add constraint "bot_command_translations_natural_key" unique nulls not distinct ("command_id", "option_id", "choice_id", "locale", "field")"#).statement().await?;

    Ok(())
}
