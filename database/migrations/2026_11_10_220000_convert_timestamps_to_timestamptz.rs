use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("set local lock_timeout = '10s'").statement().await?;
    tx.query("DO $$
DECLARE
    target record;
    alterations text;
BEGIN
    FOR target IN
        SELECT * FROM (VALUES
            ('bot_command_options', ARRAY['created_at', 'updated_at']),
            ('failed_jobs', ARRAY['failed_at']),
            ('faq_entries', ARRAY['created_at', 'updated_at']),
            ('personal_access_tokens', ARRAY['created_at', 'updated_at', 'expires_at', 'last_used_at']),
            ('translation_credit_override_proposals', ARRAY['created_at', 'updated_at', 'rejected_at']),
            ('translation_credit_overrides', ARRAY['created_at', 'updated_at']),
            ('translation_progress', ARRAY['created_at', 'updated_at']),
            ('translators', ARRAY['created_at', 'updated_at'])
        ) AS listed(table_name, column_names)
    LOOP
        SELECT string_agg(format($f$alter column %I type timestamptz using %I at time zone 'Europe/Budapest'$f$, column_name, column_name), ', ')
        INTO alterations
        FROM information_schema.columns
        WHERE table_schema = current_schema()
          AND table_name = target.table_name
          AND column_name = ANY (target.column_names)
          AND data_type = 'timestamp without time zone';
        IF alterations IS NOT NULL THEN
            EXECUTE format('alter table %I %s', target.table_name, alterations);
        END IF;
    END LOOP;
END $$").statement().await?;

    Ok(())
}
