use laravel::db::Transaction;

/// `table.timestamp()` and `table.timestamps()` create `timestamp without time zone` columns on PostgreSQL, the framework's own tables
/// included, and no column here should leave open which zone it is in. The values are UTC: every connection the framework opens sets
/// its session to UTC. Columns that already have a time zone, as in a database that came from the PHP app, are not touched.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "DO $$
         DECLARE r record;
         BEGIN
             FOR r IN
                 SELECT c.table_name,
                        string_agg(format('ALTER COLUMN %I TYPE timestamptz USING %I AT TIME ZONE ''UTC''', c.column_name, c.column_name), ', ') AS changes
                 FROM information_schema.columns c
                 JOIN information_schema.tables t USING (table_schema, table_name)
                 WHERE c.table_schema = current_schema()
                   AND t.table_type = 'BASE TABLE'
                   AND c.data_type = 'timestamp without time zone'
                 GROUP BY c.table_name
             LOOP
                 EXECUTE format('ALTER TABLE %I %s', r.table_name, r.changes);
             END LOOP;
         END $$",
    )
    .statement()
    .await?;

    Ok(())
}
