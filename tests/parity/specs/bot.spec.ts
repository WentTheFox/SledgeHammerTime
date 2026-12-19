import http from 'node:http';
import { BOT_SECRET, apiKeys, botCommands, creditProposals, people } from '../db/fixture';
import { INTERNAL_API_SECRET, SIDES, type Side } from '../stack/env';
import { type Pair, expect, test } from '../support/pair';

/**
 * Everything HammerTimeBot asks of the website, sent the way it sends it: the bot's webhook calls `/api/*` with its token, and its
 * API server calls `/internal/*` with the shared secret. Both apps have to answer the same and store the same.
 */

type Answer = { status: number; retryAfter: string | undefined; body: unknown };

function send(pair: Pair, side: Side, method: string, path: string, token: string, body?: unknown, headers: Record<string, string> = {}) {
    const payload = body === undefined ? undefined : JSON.stringify(body);

    return new Promise<Answer>((resolve, reject) => {
        const request = http.request(
            {
                ...pair.address(side),
                path,
                method,
                headers: {
                    ...pair.address(side).headers,
                    Authorization: `Bearer ${token}`,
                    ...(payload === undefined ? {} : { 'Content-Type': 'application/json', 'Content-Length': Buffer.byteLength(payload) }),
                    ...headers,
                },
            },
            (response) => {
                let text = '';
                response.setEncoding('utf8');
                response.on('data', (chunk) => (text += chunk));
                response.on('end', () => {
                    let parsed: unknown = text;
                    try {
                        parsed = JSON.parse(text);
                    } catch {
                        // compared as text
                    }
                    resolve({ status: response.statusCode ?? 0, retryAfter: response.headers['retry-after'], body: parsed });
                });
            },
        );
        request.on('error', reject);
        request.end(payload);
    });
}

async function both(pair: Pair, request: (side: Side) => Promise<Answer>) {
    const [a, b] = await Promise.all(SIDES.map(request));

    return { a, b };
}

const bot = (pair: Pair, method: string, path: string, body?: unknown) =>
    both(pair, (side) => send(pair, side, method, `/api${path}`, `1|${BOT_SECRET}`, body));

const apiServer = (pair: Pair, method: string, path: string, body?: unknown) =>
    both(pair, (side) => send(pair, side, method, `/internal${path}`, INTERNAL_API_SECRET, body, { Accept: 'application/json' }));

function same({ a, b }: { a: Answer; b: Answer }, status: number) {
    expect(a.status, JSON.stringify(a.body)).toBe(status);
    expect(b.status, JSON.stringify(b.body)).toBe(status);
    expect(b.body).toEqual(a.body);

    return a.body;
}

const reader = people.multi.discord[0].id;

test.describe('the bot', () => {
    for (const [name, id] of Object.entries({ 'with stored settings': reader, 'without any': people.plain.discord[0].id, unknown: '999999999999999999' })) {
        test(`reads the settings of an account ${name}`, async ({ pair }) => {
            same(await bot(pair, 'GET', `/settings/${id}`), 200);
        });
    }

    test('gets a login link for /settings', async ({ pair }) => {
        const { a, b } = await bot(pair, 'POST', `/login-link/${reader}/hu`, { name: 'multimorgan', display_name: 'Multi Morgan', discriminator: '0', avatar: null });
        for (const answer of [a, b]) {
            expect(answer.status, JSON.stringify(answer.body)).toBe(200);
            const body = answer.body as { loginUrl: string; expiresAt: number };
            expect(Object.keys(body).sort()).toEqual(['expiresAt', 'loginUrl']);
            expect(new URL(body.loginUrl).pathname).toBe(`/bot-login/${reader}/hu`);
            expect(Number.isInteger(body.expiresAt)).toBe(true);
        }
    });

    // In the cluster the bot reaches the website by its service name, and the link is for a person to open. Only the Rust app
    // is asked: the PHP app puts the service name in the link.
    test('gets a public login link when it asks over the cluster network', async ({ pair }) => {
        const answer = await send(pair, 'b', 'POST', `/api/login-link/${reader}/hu`, `1|${BOT_SECRET}`, { name: 'multimorgan', discriminator: '0' }, { Host: 'web.sledgehammertime.svc' });
        expect(answer.status, JSON.stringify(answer.body)).toBe(200);
        const { loginUrl } = answer.body as { loginUrl: string };
        expect(new URL(loginUrl).origin).toBe('http://hammertime.localhost');

        // And the signature holds at that address
        await pair.pages.b.goto(loginUrl);
        await expect(pair.pages.b.locator('form[method="post" i] button[type="submit"]')).toBeVisible();
    });

    test('is not answered under a hostname nobody configured', async ({ pair }) => {
        const answer = await send(pair, 'b', 'GET', `/api/settings/${reader}`, `1|${BOT_SECRET}`, undefined, { Host: 'evil.example' });
        expect(answer.status).toBe(400);
    });

    test('registers its commands', async ({ pair }) => {
        const commands = [
            {
                id: botCommands[0].id,
                name: 'at',
                description: 'A new description',
                type: 1,
                name_localizations: { hu: 'ekkor' },
                description_localizations: { hu: 'Új leírás', de: 'Neue Beschreibung' },
                options: [
                    { name: 'hour', description: 'The hour', type: 4, required: true, name_localizations: { hu: 'óra' } },
                    { name: 'style', description: 'A new option', type: 3, choices: [{ name: 'Short', value: 'short', name_localizations: { hu: 'Rövid' } }] },
                ],
            },
            { id: '300000000000000009', name: 'fresh', description: 'A new command', type: 1 },
        ];
        const { a, b } = await bot(pair, 'PUT', '/bot-commands', commands);
        for (const answer of [a, b]) {
            expect(answer.status, JSON.stringify(answer.body)).toBe(200);
            expect(Array.isArray(answer.body)).toBe(true);
            expect((answer.body as { name: string }[]).map((command) => command.name)).toEqual(['at', 'fresh']);
        }
        await pair.storedAlike('SELECT id, name, description, type, deleted_at FROM bot_commands ORDER BY id');
        await pair.storedAlike(
            'SELECT c.name AS command, o.name, o.description, o.type, o.required, o."order" FROM bot_command_options o JOIN bot_commands c ON c.id = o.bot_command_id WHERE o.deleted_at IS NULL ORDER BY c.name, o.name, o.type',
        );
        await pair.storedAlike('SELECT command_id, locale, field, value FROM bot_command_translations ORDER BY command_id, locale, field, value');
    });

    test('registers its time zones', async ({ pair }) => {
        same(await bot(pair, 'PUT', '/bot-timezones', { timezones: ['UTC', 'Europe/Budapest', 'Pacific/Auckland'] }), 204);
        await pair.storedAlike('SELECT name FROM bot_timezones ORDER BY name');
    });

    test('publishes the FAQ', async ({ pair }) => {
        same(
            await bot(pair, 'PUT', '/faq-entries', {
                entries: [
                    { identifier: 7, topic: 'Formatting', source_text: 'Some **bold**, `code` and a [link](https://example.com).\nAsk <@100000000000000001> in <#100000000000000002> or ping <@&100000000000000003>.' },
                    { identifier: 8, topic: 'Plain', source_text: 'Nothing special.' },
                ],
                channels: [{ id: '100000000000000002', name: 'support' }],
                users: [{ id: '100000000000000001', name: 'Went' }],
                roles: [{ id: '100000000000000003', name: 'Helpers' }],
                guild_id: '100000000000000004',
            }),
            200,
        );
        await pair.storedAlike('SELECT identifier, topic, source_text, converted_html FROM faq_entries ORDER BY identifier');
    });

    test('reports a command that was run', async ({ pair }) => {
        same(await bot(pair, 'POST', '/command-telemetry', { locale: 'hu', commandId: botCommands[0].id, options: [{ name: 'hour', type: 4 }] }), 200);
        await pair.storedAlike('SELECT id, total_executions FROM bot_commands ORDER BY id');
    });

    test('is told about a command the website does not know', async ({ pair }) => {
        same(await bot(pair, 'POST', '/command-telemetry', { locale: 'hu', commandId: '399999999999999999', options: [] }), 404);
    });

    test('reports how a webhook delivery went', async ({ pair }) => {
        same(await bot(pair, 'POST', '/webhook-deliveries', { status_code: 200, duration_ms: 123, occurred_at: new Date().toISOString() }), 200);
    });

    for (const decision of ['approve', 'reject'] as const) {
        test(`passes on a reviewer who pressed ${decision}`, async ({ pair }) => {
            const reviewer = people.plain;
            await pair.execute(`UPDATE users SET horizon_access = true WHERE name = '${reviewer.name}'`);
            const approver = { id: reviewer.discord[0].id, username: 'Parity Pat', global_name: 'Parity Pat', discriminator: '0', avatar: null };
            same(await bot(pair, 'POST', `/credit-overrides/${creditProposals[0].id}/review`, { decision, approver }), 200);
            await pair.storedAlike('SELECT crowdin_user_id, language_code, display_name, url, approved_by, approved_at IS NOT NULL AS approved FROM translation_credit_overrides ORDER BY crowdin_user_id, language_code');
            await pair.storedAlike('SELECT id, rejected_by, rejected_at IS NOT NULL AS rejected FROM translation_credit_override_proposals ORDER BY id');
        });
    }

    test('passes on a press by somebody who may not review', async ({ pair }) => {
        const approver = { id: people.plain.discord[0].id, username: 'Parity Pat', global_name: 'Parity Pat', discriminator: '0', avatar: null };
        same(await bot(pair, 'POST', `/credit-overrides/${creditProposals[0].id}/review`, { decision: 'approve', approver }), 200);
        await pair.storedAlike('SELECT id FROM translation_credit_override_proposals ORDER BY id');
    });

    // The bot tells "already handled" from a failure by this status
    test('is told that a proposal is gone', async ({ pair }) => {
        const approver = { id: people.plain.discord[0].id, username: 'Parity Pat', global_name: 'Parity Pat', discriminator: '0', avatar: null };
        const { a, b } = await bot(pair, 'POST', '/credit-overrides/00000000-0000-4000-9999-000000000000/review', { decision: 'approve', approver });
        expect([a.status, b.status]).toEqual([404, 404]);
    });

    test('refreshes the cached app page when it registers commands', async ({ pair }) => {
        const before = await Promise.all(SIDES.map((side) => pair.get(side, '/en/app')));
        for (const [i, response] of before.entries()) {
            expect(response.status, pair.kind(SIDES[i])).toBe(200);
            expect(response.headers['last-modified'], pair.kind(SIDES[i])).toBeTruthy();
        }
        const cached = await Promise.all(
            SIDES.map((side) => pair.get(side, '/en/app', { 'If-Modified-Since': String(before[SIDES.indexOf(side)].headers['last-modified']) })),
        );
        expect(cached.map((response) => response.status)).toEqual([304, 304]);

        // Last-Modified has one-second resolution
        await new Promise((resolve) => setTimeout(resolve, 1100));
        const updated = await bot(pair, 'PUT', '/bot-commands', [{ id: botCommands[0].id, name: 'at', description: 'Changed', type: 1 }]);
        expect([updated.a.status, updated.b.status]).toEqual([200, 200]);
        const names = (body: unknown) => (body as { id: string; name: string }[]).map(({ id, name }) => ({ id, name }));
        expect(names(updated.b.body)).toEqual(names(updated.a.body));

        const after = await Promise.all(
            SIDES.map((side) => pair.get(side, '/en/app', { 'If-Modified-Since': String(before[SIDES.indexOf(side)].headers['last-modified']) })),
        );
        expect(after.map((response) => response.status)).toEqual([200, 200]);
    });

    test('does not open its endpoints to a key made on the website', async ({ pair }) => {
        const key = apiKeys[0];
        const token = `${key.id}|parity-key-${key.id}`;
        const { a, b } = await both(pair, (side) =>
            send(pair, side, 'GET', `/api/settings/${reader}`, token, undefined, { Accept: 'application/json' }),
        );
        expect([a.status, b.status]).toEqual([401, 401]);
        expect(b.body).toEqual(a.body);
    });

    test('does not let the API server service key do what the bot does', async ({ pair }) => {
        await pair.execute(`UPDATE personal_access_tokens SET abilities = '["act-as-discord-user"]' WHERE id = 1`);
        const { a, b } = await both(pair, (side) =>
            send(pair, side, 'GET', `/api/settings/${reader}`, `1|${BOT_SECRET}`, undefined, { Accept: 'application/json' }),
        );
        expect([a.status, b.status]).toEqual([403, 403]);
        expect(b.body).toEqual(a.body);
    });

    test('asks for the bot token before importing translators', async ({ pair }) => {
        const { a, b } = await both(pair, (side) =>
            send(pair, side, 'POST', '/api/import-crowdin-translators', '', {}, { Accept: 'application/json' }),
        );
        expect([a.status, b.status]).toEqual([401, 401]);
        expect(b.body).toEqual(a.body);
    });

    test('is asked to come back later during a deploy', async ({ pair }) => {
        try {
            await pair.readOnly(true);
            const { a, b } = await bot(pair, 'PUT', '/bot-timezones', { timezones: ['UTC'] });
            expect([a.status, b.status]).toEqual([503, 503]);
            same(await bot(pair, 'GET', `/settings/${reader}`), 200);
        } finally {
            await pair.readOnly(false);
        }
    });
});

test.describe('the API server', () => {
    const userKey = apiKeys[0];

    test('validates a user key', async ({ pair }) => {
        same(await apiServer(pair, 'POST', '/keys/validate', { token: `${userKey.id}|parity-key-${userKey.id}` }), 200);
    });

    test('validates the service key', async ({ pair }) => {
        await pair.execute(`UPDATE personal_access_tokens SET abilities = '["act-as-discord-user"]' WHERE id = 1`);
        same(await apiServer(pair, 'POST', '/keys/validate', { token: `1|${BOT_SECRET}` }), 200);
    });

    test('does not take a wildcard token for the service key', async ({ pair }) => {
        same(await apiServer(pair, 'POST', '/keys/validate', { token: `1|${BOT_SECRET}` }), 401);
    });

    test('is told that a key is unknown', async ({ pair }) => {
        same(await apiServer(pair, 'POST', '/keys/validate', { token: '2|not-the-key' }), 401);
    });

    test('is told that a key has expired', async ({ pair }) => {
        await pair.execute(`UPDATE personal_access_tokens SET expires_at = now() - interval '1 hour' WHERE id = ${userKey.id}`);
        same(await apiServer(pair, 'POST', '/keys/validate', { token: `${userKey.id}|parity-key-${userKey.id}` }), 401);
    });

    test('stops accepting a key whose account was unlinked', async ({ pair }) => {
        await pair.execute(`UPDATE discord_users SET user_id = NULL WHERE id = ${userKey.discordId}`);
        same(await apiServer(pair, 'POST', '/keys/validate', { token: `${userKey.id}|parity-key-${userKey.id}` }), 401);
    });

    test('needs the token to check', async ({ pair }) => {
        const { a, b } = await apiServer(pair, 'POST', '/keys/validate', {});
        expect([a.status, b.status]).toEqual([422, 422]);
        const fields = (answer: Answer) => Object.keys((answer.body as { errors: Record<string, string[]> }).errors);
        expect(fields(b)).toEqual(fields(a));
    });

    test('is refused with the wrong secret', async ({ pair }) => {
        const { a, b } = await both(pair, (side) => send(pair, side, 'GET', `/internal/settings/${reader}`, 'not-the-secret-at-all', undefined, { Accept: 'application/json' }));
        expect([a.status, b.status]).toEqual([403, 403]);
    });

    test('is not opened by a key, even a valid one', async ({ pair }) => {
        const token = `${userKey.id}|parity-key-${userKey.id}`;
        const { a, b } = await both(pair, (side) =>
            send(pair, side, 'POST', '/internal/keys/validate', token, { token }, { Accept: 'application/json' }),
        );
        expect([a.status, b.status]).toEqual([403, 403]);
        expect(b.body).toEqual(a.body);
    });

    test('reads settings', async ({ pair }) => {
        same(await apiServer(pair, 'GET', `/settings/${reader}`), 200);
    });

    test('returns defaults for an account that never stored any setting', async ({ pair }) => {
        same(await apiServer(pair, 'GET', '/settings/999999999999999999'), 200);
    });

    test('changes and resets settings', async ({ pair }) => {
        same(await apiServer(pair, 'PATCH', `/settings/${reader}`, { timezone: 'Asia/Tokyo', header: null, ephemeral: true }), 200);
        await pair.storedAlike('SELECT discord_user_id, setting, value::jsonb FROM settings ORDER BY discord_user_id, setting');
    });

    test('is told which setting was invalid', async ({ pair }) => {
        const { a, b } = await apiServer(pair, 'PATCH', `/settings/${reader}`, { format: 'not-a-format' });
        expect([a.status, b.status]).toEqual([422, 422]);
        const fields = (answer: Answer) => Object.keys((answer.body as { errors: Record<string, string[]> }).errors);
        expect(fields(b)).toEqual(fields(a));
    });

    test('checks every setting value it is given', async ({ pair }) => {
        const { a, b } = await apiServer(pair, 'PATCH', `/settings/${reader}`, {
            timezone: 'Nowhere/Land',
            defaultAtHour: 24,
            columns: 'sideways',
        });
        expect([a.status, b.status]).toEqual([422, 422]);
        const fields = (answer: Answer) => Object.keys((answer.body as { errors: Record<string, string[]> }).errors).sort();
        expect(fields(b)).toEqual(fields(a));
    });

    test('is told that an account is unknown', async ({ pair }) => {
        same(await apiServer(pair, 'PATCH', '/settings/999999999999999999', { header: true }), 404);
    });

    for (const source of ['api', 'mcp'] as const) {
        test(`records a command run over ${source}`, async ({ pair }) => {
            same(await apiServer(pair, 'POST', '/command-telemetry', { commandName: 'at', locale: 'hu', source, options: [{ name: 'hour', type: 4 }] }), 200);
            await pair.storedAlike('SELECT id, total_executions FROM bot_commands ORDER BY id');
        });
    }

    test('is told that a command is unknown', async ({ pair }) => {
        same(await apiServer(pair, 'POST', '/command-telemetry', { commandName: 'nope', locale: 'en-US', source: 'api', options: [] }), 404);
    });

    test('keeps validating keys but rejects writes during a deploy', async ({ pair }) => {
        const token = `${userKey.id}|parity-key-${userKey.id}`;
        try {
            await pair.readOnly(true);
            same(await apiServer(pair, 'POST', '/keys/validate', { token }), 200);
            await pair.stored(`SELECT count(*)::int AS count FROM personal_access_tokens WHERE id = ${userKey.id} AND last_used_at IS NULL`, [
                { count: 1 },
            ]);
            const settings = await apiServer(pair, 'PATCH', `/settings/${reader}`, { header: false });
            expect([settings.a.status, settings.b.status]).toEqual([503, 503]);
            expect(settings.b.retryAfter).toBe(settings.a.retryAfter);
            const telemetry = await apiServer(pair, 'POST', '/command-telemetry', { commandName: 'at', locale: 'en', source: 'api' });
            expect([telemetry.a.status, telemetry.b.status]).toEqual([503, 503]);
        } finally {
            await pair.readOnly(false);
        }
    });
});

test.describe('the public API', () => {
    for (const path of ['/user', '/crowdin-translator-credits']) {
        test(`answers /api${path} the same`, async ({ pair }) => {
            same(await bot(pair, 'GET', path), 200);
        });
    }
});
