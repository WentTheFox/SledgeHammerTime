use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("DO $$
DECLARE
    col record;
    highest bigint;
    next_id bigint;
BEGIN
    FOR col IN
        SELECT c.table_name, c.column_name,
               pg_get_serial_sequence(quote_ident(c.table_schema) || '.' || quote_ident(c.table_name), c.column_name) AS seq
        FROM information_schema.columns c
        JOIN information_schema.tables t ON t.table_schema = c.table_schema AND t.table_name = c.table_name
        WHERE c.table_schema = current_schema() AND t.table_type IN ('BASE TABLE', 'LOCAL TEMPORARY')
    LOOP
        CONTINUE WHEN col.seq IS NULL;
        BEGIN
            EXECUTE format('SELECT max(%I) FROM %I', col.column_name, col.table_name) INTO highest;
            CONTINUE WHEN highest IS NULL;
            EXECUTE format('SELECT CASE WHEN is_called THEN last_value + 1 ELSE last_value END FROM %s', col.seq) INTO next_id;
            IF highest >= next_id THEN
                PERFORM setval(col.seq, highest, true);
                RAISE NOTICE 'Moved the id sequence of %.% that was behind its table', col.table_name, col.column_name;
            END IF;
        EXCEPTION WHEN OTHERS THEN
            RAISE WARNING 'Could not check the id sequence of %.%: %', col.table_name, col.column_name, SQLERRM;
        END;
    END LOOP;
END $$").statement().await?;

    Ok(())
}
