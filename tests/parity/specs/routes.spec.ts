/**
 * The user-facing routes that are not already covered by rendering a page or by one of the write flows.
 */
import fs from 'node:fs';
import path from 'node:path';
import { people } from '../db/fixture';
import { ORIGIN, SIDES } from '../stack/env';
import { expect, type Pair, test } from '../support/pair';

/** Asserts that both apps answer a GET with the same status and, if it is a redirect, the same target */
async function sameAnswer(pair: Pair, urlPath: string, headers: Record<string, string> = {}) {
    const [a, b] = await Promise.all(SIDES.map((side) => pair.get(side, urlPath, headers)));
    // Relative and absolute spellings of the same target are the same redirect
    const target = (location: string | undefined) => location && new URL(location, ORIGIN).href;
    expect({ status: b.status, location: target(b.location) }, urlPath).toEqual({ status: a.status, location: target(a.location) });

    return [a, b];
}

test.describe('redirects', () => {
    for (const language of ['', 'hu', 'ja,en;q=0.5', 'xx']) {
        test(`/ with Accept-Language "${language}"`, async ({ pair }) => {
            await sameAnswer(pair, '/', language ? { 'Accept-Language': language } : {});
        });
    }

    for (const urlPath of ['/en/discord', '/discord', '/en/add-bot/guild', '/en/add-bot/user', '/en/add-bot/nonsense']) {
        test(urlPath, async ({ pair }) => {
            await sameAnswer(pair, urlPath);
        });
    }

    for (const urlPath of ['/app', '/api', '/legal', '/design', '/analytics', '/add-bot', '/settings', '/profile', '/login']) {
        test(`without a language: ${urlPath}`, async ({ pair }) => {
            test.fail(true, 'KNOWN_DIFFERENCES.md: paths without a language');
            await sameAnswer(pair, urlPath, { 'Accept-Language': 'hu' });
        });
    }

    for (const urlPath of ['/en/settings', '/en/profile']) {
        test(`signed out: ${urlPath}`, async ({ pair }) => {
            test.fail(true, 'KNOWN_DIFFERENCES.md: where signed-out visitors are sent');
            await sameAnswer(pair, urlPath);
        });
    }

    test('log in with Discord sends the visitor to the same consent screen', async ({ pair }) => {
        const paths = { php: '/en/oauth/redirect/discord', rust: '/oauth/redirect/discord' };
        const targets = await Promise.all(
            SIDES.map(async (side) => {
                const response = await pair.get(side, paths[pair.kind(side)]);
                expect(response.status, pair.kind(side)).toBe(302);
                const url = new URL(response.location!);

                // Discord serves the consent screen with and without the /api prefix
                return { host: url.host, path: url.pathname.replace(/^\/api/, ''), scopes: url.searchParams.get('scope')?.split(/[ +]/).sort() };
            }),
        );
        expect(targets[1]).toEqual(targets[0]);
    });
});

test.describe('sign in and out', () => {
    test('/en/login sends the visitor to sign in', async ({ pair }) => {
        const responses = await Promise.all(SIDES.map((side) => pair.get(side, '/en/login')));
        for (const response of responses) {
            expect(response.status).toBe(302);
            expect(response.location).toMatch(/discord/);
        }
    });

    test('a denied OAuth callback', async ({ pair }) => {
        await sameAnswer(pair, '/oauth/callback/discord?error=access_denied');
    });

    for (const [name, urlPath] of [
        ['without an id', '/bot-login'],
        ['without a language', `/bot-login/${people.plain.discord[0].id}`],
        ['without a signature', `/bot-login/${people.plain.discord[0].id}/en`],
        ['with a forged signature', `/bot-login/${people.plain.discord[0].id}/en?expires=9999999999&signature=forged`],
    ]) {
        test(`a bot login link ${name}`, async ({ pair }) => {
            test.fail(name.includes('signature'), 'KNOWN_DIFFERENCES.md: invalid bot login links');
            const [a, b] = await Promise.all(SIDES.map((side) => pair.get(side, urlPath)));
            expect(b.status, urlPath).toBe(a.status);
        });
    }

    test('the user menu marks the current page', async ({ pair }) => {
        await pair.loginAs('plain');
        await pair.visit('/en/profile');
        await pair.both((page) => page.locator('.user-menu button').first().click());
        await pair.checkpoint('menu-open');
    });

    for (const from of ['/en', '/en/profile']) {
        test(`logging out from the user menu on ${from}`, async ({ pair }) => {
            await pair.loginAs('plain');
            await pair.visit(from);
            await pair.both((page) => expect(page.locator('.user-menu')).toContainText(people.plain.name));
            await pair.both((page) => page.locator('.user-menu button').first().click());
            await pair.both(async (page) => {
                const loggedOut = page.waitForRequest((request) => new URL(request.url()).pathname.endsWith('/logout') && request.method() === 'POST');
                await page.getByText('Log Out', { exact: true }).dispatchEvent('click');
                await (await loggedOut).response();
            });
            // Before any reload: the menu that is already on screen has to notice
            await pair.both((page) => expect(page.locator('.user-menu')).not.toContainText(people.plain.name));
            await pair.visit('/en');
            await pair.both((page) => expect(page.locator('.user-menu')).not.toContainText(people.plain.name));
        });
    }
});

test.describe('unlinking accounts', () => {
    const alt = people.multi.discord[1].id;
    const accountsLeft = `SELECT count(*)::int AS count FROM discord_users WHERE id = ${alt} AND user_id IS NOT NULL`;

    test('a second Discord account', async ({ pair }) => {
        await pair.loginAs('multi');
        await pair.visit('/en/profile');
        const unlink = `[data-testid="unlink-discord-account-${alt}"]`;
        await pair.both((page) => page.locator(`${unlink} button`).click());
        await pair.checkpoint('confirming', { fullPage: true });

        await pair.submit((page) =>
            page.locator(`${unlink} + .collapsible, ${unlink} ~ .account-list-item-details`).first().getByRole('button', { name: /Unlink/ }),
        );
        await pair.stored(accountsLeft, [{ count: 0 }]);

        await pair.reload();
        await pair.checkpoint('unlinked', { fullPage: true });
    });

    test('the only Discord account cannot be unlinked', async ({ pair }) => {
        await pair.loginAs('plain');
        await pair.visit('/en/profile');
        await pair.both((page) =>
            expect(page.locator(`[data-testid="unlink-discord-account-${people.plain.discord[0].id}"] button`)).toBeDisabled(),
        );
    });

    test('a Crowdin account', async ({ pair }) => {
        const id = people.translator.crowdin.id;
        await pair.loginAs('translator');
        await pair.visit('/en/profile');
        const unlink = `[data-testid="unlink-crowdin-account-${id}"]`;
        await pair.both((page) => page.locator(`${unlink} button`).click());
        await pair.checkpoint('confirming', { fullPage: true });

        await pair.submit((page) =>
            page.locator(`${unlink} + .collapsible, ${unlink} ~ .account-list-item-details`).first().getByRole('button', { name: /Unlink/ }),
        );
        await pair.stored(`SELECT count(*)::int AS count FROM crowdin_users WHERE id = ${id} AND user_id IS NOT NULL`, [{ count: 0 }]);

        await pair.reload();
        await pair.checkpoint('unlinked', { fullPage: true });
    });
});

test.describe('data endpoints', () => {
    const known: Record<string, string> = {
        '/frontend/user-info': 'signed out is null instead of 401, on purpose',
        '/frontend/app-usage': 'status of an invalid query',
        '/frontend/translation-progress/nonsense': 'status of an unknown language',
        '/frontend/local-settings': 'PHP answers 500 without a session',
        '/sitemap.xml': 'the Chinese locales are listed differently',
    };
    for (const urlPath of [
        '/sitemap.xml',
        '/status',
        '/robots.txt',
        '/frontend/user-info',
        '/frontend/app-usage',
        '/frontend/webhook-delivery-stats',
        '/frontend/analytics',
        '/frontend/translation-progress/hu',
        '/frontend/translation-progress/nonsense',
        '/frontend/local-settings',
        '/frontend/local-user-info/nonsense/1',
    ]) {
        test(urlPath, async ({ pair }) => {
            test.fail(urlPath in known, `KNOWN_DIFFERENCES.md: ${known[urlPath]}`);
            const [a, b] = await Promise.all(SIDES.map((side) => pair.get(side, urlPath, { Accept: 'application/json' })));
            expect(b.status).toBe(a.status);
            const comparable = (body: string) => {
                try {
                    return JSON.parse(body, (key, value: unknown) => {
                        // Stamped with the moment of the request
                        if (key === 'lastUpdated') return undefined;
                        // UTC is spelled Z by one and +00:00 by the other
                        if (key === 'bucket' && typeof value === 'string') return new Date(value).toISOString();
                        return value;
                    }) as unknown;
                } catch {
                    // The sitemaps are formatted differently
                    return body.replace(/\s+/g, '').split('<url>');
                }
            };
            if (a.status < 400) expect(comparable(b.body)).toEqual(comparable(a.body));
        });
    }

    test('/frontend/ntp', async ({ pair }) => {
        const [a, b] = await Promise.all(SIDES.map((side) => pair.get(side, '/frontend/ntp', { Accept: 'application/json' })));
        expect(b.status).toBe(a.status);
        expect(Object.keys(JSON.parse(b.body) as object).sort()).toEqual(Object.keys(JSON.parse(a.body) as object).sort());
    });

    test('local settings are persisted across a reload', async ({ pair }) => {
        await pair.loginAs('plain');
        await pair.visit('/en');
        await pair.both(async (page) => {
            const saved = page.waitForResponse(
                (response) => response.url().includes('/frontend/local-settings') && response.request().method() === 'POST',
            );
            await page.locator('#separate-inputs').evaluate((el: HTMLInputElement) => el.click());
            expect((await saved).status()).toBeLessThan(400);
        });
        await pair.reload();
        await pair.checkpoint('separate-inputs-after-reload');
    });
});

/**
 * Keeps the suite honest as routes are added: every path the Rust app serves to people must be claimed by a test here or
 * be listed with the reason it is not.
 */
test('every user-facing route is covered', () => {
    const covered = new Set([
        '/', '/robots.txt', '/sitemap.xml', '/status', '/discord', '/legal', '/design', '/app', '/api', '/analytics',
        '/add-bot', '/add-bot/{install_type}',
        '/frontend/user-info', '/frontend/translation-progress/{language}', '/frontend/local-user-info/{provider}/{id}',
        '/frontend/analytics', '/frontend/app-usage', '/frontend/webhook-delivery-stats', '/frontend/ntp', '/frontend/local-settings',
        '/login', '/oauth/redirect/{provider}', '/oauth/callback/{provider}', '/bot-login/{discord_user_id}/{locale}', '/logout',
        '/settings', '/settings/{discord_user_id}', '/profile',
        '/profile/discord-users/{discord_user_id}', '/profile/crowdin-users/{crowdin_user_id}',
        '/credit-overrides/{crowdin_user}/{language_code}', '/credit-overrides/{crowdin_user}/{language_code}/copy',
        '/credit-overrides/{crowdin_user}/{language_code}/proposal',
        '/api-keys', '/api-keys/{token_id}/rotate', '/api-keys/{token_id}',
        '/{language}', '/{language}/discord', '/{language}/login', '/{language}/legal', '/{language}/design', '/{language}/app',
        '/{language}/api', '/{language}/analytics', '/{language}/add-bot', '/{language}/add-bot/{install_type}',
        '/{language}/settings', '/{language}/profile',
    ]);
    const exempt: Record<string, string> = {
        '/favicon.ico': 'a static file',
        '/auth/{provider}/redirect': 'Rust only: the framework spelling of /oauth/redirect/{provider}',
        '/auth/{provider}/callback': 'Rust only: the framework spelling of /oauth/callback/{provider}',
        '/oauth/callback-auth/{provider}': 'needs a completed Discord consent',
        '/profile/account-links/{provider}': 'starts a consent at the provider',
        '/profile/github-users/{github_user_id}': 'needs an account linked through a completed GitHub consent',
        '/contributor-credits/{github_id}': 'Rust only: tests/contributor_credits.rs',
        '/contributor-credits/{github_id}/proposal': 'Rust only: tests/contributor_credits.rs',
        '/welcome': 'Rust only',
        '/localization': 'Rust only',
    };

    const source = fs.readFileSync(path.join(import.meta.dirname, '../../../src/routes/web.rs'), 'utf8');
    const routes = [...source.matchAll(/route\s*\.\s*(?:get|post|put|patch|delete)\(\s*"([^"]+)"/g)].map((match) => match[1]);
    expect(routes.length).toBeGreaterThan(40);
    expect(routes.filter((route) => !covered.has(route) && !(route in exempt))).toEqual([]);
});
