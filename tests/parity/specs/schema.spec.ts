import { test } from '../support/pair';

// What only the Rust app has: the framework's tables and the contributor credit overrides. Everything else has to be exactly
// what the PHP app has.
const rustOnly = `('sessions', 'cache', 'cache_locks', 'jobs', 'rust_failed_jobs', 'job_batches', 'job_batch_jobs', 'contributor_credit_overrides', 'contributor_credit_override_proposals')`;

test.describe('the two apps share a database schema', () => {
    test('columns', async ({ pair }) => {
        await pair.storedAlike(`
            SELECT table_name, column_name, data_type, character_maximum_length, numeric_precision, numeric_scale, is_nullable, column_default
            FROM information_schema.columns
            WHERE table_schema = 'public' AND table_name NOT IN ${rustOnly}
            ORDER BY table_name, ordinal_position`);
    });

    test('constraints', async ({ pair }) => {
        await pair.storedAlike(`
            SELECT c.relname AS table_name, con.conname AS name, pg_get_constraintdef(con.oid) AS definition
            FROM pg_constraint con
            JOIN pg_class c ON c.oid = con.conrelid
            JOIN pg_namespace n ON n.oid = c.relnamespace
            WHERE n.nspname = 'public' AND con.contype <> 'n' AND c.relname NOT IN ${rustOnly}
            ORDER BY 1, 2`);
    });

    test('indexes', async ({ pair }) => {
        await pair.storedAlike(`
            SELECT tablename, indexname, indexdef FROM pg_indexes
            WHERE schemaname = 'public' AND tablename NOT IN ${rustOnly}
            ORDER BY 1, 2`);
    });

    test('migration names, so neither app has anything to run on the other\'s database', async ({ pair }) => {
        await pair.storedAlike(`
            SELECT migration FROM migrations
            WHERE migration NOT IN ('2026_12_18_000000_create_framework_tables', '2026_12_18_000100_create_contributor_credit_override_tables')
            ORDER BY migration`);
    });
});
