use laravel::db::Transaction;

/// Hiding a translation credit used to exist only as a credit override, which is deleted with the account that made it. A database
/// that came from the PHP app has the column already.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE translators ADD COLUMN IF NOT EXISTS hide boolean NOT NULL DEFAULT false")
        .statement()
        .await?;

    tx.query(
        "UPDATE translators t SET hide = true
         FROM translation_credit_overrides o
         WHERE o.hide AND o.crowdin_user_id = t.crowdin_user_id AND o.language_code = t.language_code",
    )
    .statement()
    .await?;

    // The import used to skip hidden translators and clean up their rows
    tx.query(
        "INSERT INTO translators (project_id, crowdin_user_id, language_code, hide, created_at, updated_at)
         SELECT COALESCE((SELECT max(project_id) FROM translation_progress), 0), o.crowdin_user_id, o.language_code, true, now(), now()
         FROM translation_credit_overrides o
         WHERE o.hide AND NOT EXISTS (
             SELECT 1 FROM translators t WHERE t.crowdin_user_id = o.crowdin_user_id AND t.language_code = o.language_code
         )",
    )
    .statement()
    .await?;

    Ok(())
}
