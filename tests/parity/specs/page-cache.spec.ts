import { SIDES } from '../stack/env';
import { expect, test } from '../support/pair';

const cachedPages = ['/en', '/en/app', '/en/legal', '/en/analytics'];

test.describe('page cache', () => {
    test('the public pages carry validators and answer not modified', async ({ pair }) => {
        for (const path of cachedPages) {
            const first = await Promise.all(SIDES.map((side) => pair.get(side, path)));
            for (const [i, response] of first.entries()) {
                expect(response.status, `${path} on ${pair.kind(SIDES[i])}`).toBe(200);
                const directives = String(response.headers['cache-control'])
                    .split(',')
                    .map((directive) => directive.trim())
                    .sort();
                expect(directives, `${path} on ${pair.kind(SIDES[i])}`).toEqual(['max-age=0', 'must-revalidate', 'public']);
                expect(response.headers['last-modified'], `${path} on ${pair.kind(SIDES[i])}`).toBeTruthy();
            }

            const cached = await Promise.all(
                SIDES.map((side) =>
                    pair.get(side, path, { 'If-Modified-Since': String(first[SIDES.indexOf(side)].headers['last-modified']) }),
                ),
            );
            expect(cached.map((response) => response.status), path).toEqual([304, 304]);
        }
    });

    test('a query is answered from the cached page but never fills it', async ({ pair }) => {
        for (const side of SIDES) {
            const queried = await pair.get(side, '/en?t=1792969080');
            expect(queried.status, pair.kind(side)).toBe(200);
            expect(queried.headers['last-modified'], pair.kind(side)).toBeUndefined();

            const plain = await pair.get(side, '/en');
            expect(plain.status, pair.kind(side)).toBe(200);
            expect(plain.headers['last-modified'], pair.kind(side)).toBeTruthy();

            for (const query of ['t=1792969080', 'tz=Asia%2FShanghai', 't=1792969080&tz=GMT%2000:00']) {
                const hit = await pair.get(side, `/en?${query}`);
                expect(hit.status, `${query} on ${pair.kind(side)}`).toBe(200);
                expect(hit.headers['last-modified'], `${query} on ${pair.kind(side)}`).toBeTruthy();
            }
        }
    });

    test('cached pages carry no visitor data or language credits', async ({ pair }) => {
        await pair.loginAs('translator');
        for (const path of cachedPages) {
            const pages = await Promise.all(
                SIDES.map((side) => pair.pages[side].evaluate(async (path) => (await fetch(path)).text(), path)),
            );
            for (const [i, html] of pages.entries()) {
                const match = html.match(/<script[^>]*\bdata-page="app"[^>]*>([\s\S]*?)<\/script>/);
                expect(match, `${path} on ${pair.kind(SIDES[i])}`).not.toBeNull();
                const page = JSON.parse(match![1]) as { props: { auth?: { user?: unknown }; crowdinData?: unknown } };
                expect(page.props.auth?.user ?? null, `${path} on ${pair.kind(SIDES[i])}`).toBeNull();
                expect(page.props.crowdinData ?? null, `${path} on ${pair.kind(SIDES[i])}`).toBeNull();
            }
        }
    });
});
