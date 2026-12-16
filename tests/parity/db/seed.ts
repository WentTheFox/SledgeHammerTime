import { createHash } from 'node:crypto';
import type { Client } from 'pg';
import type { Kind } from '../stack/env';
import * as f from './fixture';

type Row = Record<string, unknown>;
type Tables = [table: string, rows: Row[]][];

const sha256 = (value: string) => createHash('sha256').update(value).digest('hex');
const json = (value: unknown) => JSON.stringify(value);

/** The fixture as rows of one app's schema. They differ in how a user is identified and in where API tokens live. */
function render(kind: Kind): Tables {
    const php = kind === 'php';
    const userId = (n: number | null) =>
        n === null || !php ? n : `00000000-0000-4000-8000-${String(n).padStart(12, '0')}`;
    // Tables whose id is a UUID in PHP and a sequence in Rust
    const phpId = (group: string, n: number) =>
        php ? { id: `00000000-0000-4000-${group}-${String(n).padStart(12, '0')}` } : {};
    const stamps = { created_at: f.NOW, updated_at: f.NOW };
    const people: f.Person[] = Object.values(f.people);
    const project_id = f.CROWDIN_PROJECT_ID;

    const tokens = [
        { id: 1, user: f.CONSOLE_USER, discordId: null, name: 'Bot token', scopes: php ? ['*'] : ['bot-endpoints'], created: f.NOW, expires: null },
        ...f.apiKeys,
    ].map((key) => {
        const shared = {
            id: key.id,
            name: key.name,
            abilities: json(key.scopes),
            discord_user_id: key.discordId,
            expires_at: key.expires,
            created_at: key.created,
            updated_at: key.created,
        };
        const hash = sha256(key.id === 1 ? f.BOT_SECRET : `parity-key-${key.id}`);

        return php
            ? { ...shared, tokenable_type: 'App\\Models\\User', tokenable_id: userId(key.user), token: hash }
            : { ...shared, user_id: key.user, token_hash: hash };
    });

    return [
        [
            'users',
            [{ user: f.CONSOLE_USER, name: 'Console' }, ...people].map((p) => ({ id: userId(p.user), name: p.name, ...stamps })),
        ],
        [
            'discord_users',
            people.flatMap((p) =>
                p.discord.map((d) => ({ id: d.id, name: d.name, display_name: d.displayName, discriminator: d.discriminator, user_id: userId(p.user), ...stamps })),
            ),
        ],
        ['crowdin_users', f.crowdinUsers.map((u) => ({ id: u.id, username: u.username, full_name: u.fullName, user_id: userId(u.user), ...stamps }))],
        [php ? 'personal_access_tokens' : 'api_tokens', tokens],
        ['settings', f.settings.map((s) => ({ setting: s.setting, value: json(s.value), discord_user_id: s.discordId, ...stamps }))],
        ['faq_entries', f.faqEntries.map((e) => ({ identifier: e.identifier, topic: e.topic, source_text: e.text, converted_html: `<p>${e.text}</p>`, ...stamps }))],
        [
            'translators',
            f.translators.map((t, i) => ({ ...phpId('8100', i), project_id, crowdin_user_id: t.crowdinId, language_code: t.language, translated: t.translated, approved: t.approved, voted: t.voted, ...stamps })),
        ],
        [
            'translation_progress',
            f.translationProgress.map((t, i) => ({ ...phpId('8200', i), project_id, language_code: t.language, translation: t.translation, approval: t.approval, ...stamps })),
        ],
        [
            'translation_credit_overrides',
            f.creditOverrides.map((o, i) => ({ ...phpId('8300', i), crowdin_user_id: o.crowdinId, language_code: o.language, display_name: o.displayName, url: o.url, created_by: userId(o.createdBy), approved_by: userId(f.CONSOLE_USER), approved_at: o.approvedAt, ...stamps })),
        ],
        [
            'translation_credit_override_proposals',
            f.creditProposals.map((p) => ({ id: p.id, crowdin_user_id: p.crowdinId, language_code: p.language, display_name: p.displayName, url: p.url, proposed_by: userId(p.proposedBy), rejected_by: p.rejectedAt ? userId(f.CONSOLE_USER) : null, rejected_at: p.rejectedAt, ...stamps })),
        ],
        ['bot_commands', f.botCommands.map((c) => ({ id: c.id, name: c.name, description: c.description, type: 1, total_executions: c.executions, ...stamps }))],
        [
            'bot_command_options',
            f.botOptions.map((o) => ({ id: o.id, bot_command_id: o.commandId, name: o.name, description: o.description, type: o.type, required: o.required, order: o.order, min_value: o.min, max_value: o.max, total_uses: o.uses, ...stamps })),
        ],
        ['bot_command_option_choices', f.botChoices.map((c) => ({ id: c.id, bot_command_option_id: c.optionId, value: json(c.value), name: c.name }))],
        ['bot_command_translations', f.botTranslations.map((t) => ({ id: t.id, command_id: t.commandId, locale: t.locale, field: t.field, value: t.value }))],
        ['bot_timezones', f.botTimezones.map((name, i) => ({ id: `00000000-0000-4000-8400-${String(i).padStart(12, '0')}`, name }))],
        ['telemetry_usage', f.telemetryUsage.map((u) => ({ id: u.id, source_type: u.sourceType, source_id: u.sourceId, date: u.date, value: u.value }))],
        ['webhook_deliveries', f.webhookDeliveries.map((w) => ({ id: w.id, occurred_at: w.occurredAt, request_count: w.requests, error_count: w.errors, avg_duration_ms: w.avg, p95_duration_ms: w.p95 }))],
        ['page_views', f.pageViews.map((v) => ({ id: v.id, route_name: v.route, locale: v.locale, amount: v.amount, date: v.date, is_crawler: v.crawler }))],
    ];
}

async function insert(db: Client, table: string, rows: Row[]) {
    if (rows.length === 0) return;
    const columns = Object.keys(rows[0]);
    const values: unknown[] = [];
    const tuples = rows.map((row) => `(${columns.map((c) => `$${values.push(row[c] ?? null)}`).join(', ')})`);
    await db.query(`INSERT INTO "${table}" (${columns.map((c) => `"${c}"`).join(', ')}) VALUES ${tuples.join(', ')}`, values);
}

/** Puts a migrated database back to exactly the fixture */
export async function reset(db: Client, kind: Kind) {
    const { rows } = await db.query<{ tablename: string }>(
        `SELECT tablename FROM pg_tables WHERE schemaname = 'public' AND tablename <> 'migrations'`,
    );
    await db.query('BEGIN');
    try {
        await db.query(`TRUNCATE ${rows.map((r) => `"${r.tablename}"`).join(', ')} RESTART IDENTITY CASCADE`);
        for (const [table, tableRows] of render(kind)) await insert(db, table, tableRows);
        // Rows with explicit ids leave their sequences behind, and the flows under test insert more
        await db.query(`
            DO $$
            DECLARE r record; seq text; top bigint;
            BEGIN
                FOR r IN SELECT table_name FROM information_schema.columns
                    WHERE table_schema = 'public' AND column_name = 'id' AND data_type = 'bigint'
                LOOP
                    seq := pg_get_serial_sequence(quote_ident(r.table_name), 'id');
                    IF seq IS NULL THEN CONTINUE; END IF;
                    EXECUTE format('SELECT max(id) FROM %I', r.table_name) INTO top;
                    IF top IS NOT NULL THEN PERFORM setval(seq, top); END IF;
                END LOOP;
            END $$`);
        await db.query('COMMIT');
    } catch (error) {
        await db.query('ROLLBACK');
        throw error;
    }
}
