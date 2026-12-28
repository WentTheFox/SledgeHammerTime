import { type Browser, type BrowserContext, chromium, expect, type Page, test as base, type Locator } from '@playwright/test';
import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import { Client } from 'pg';
import { BOT_SECRET, NOW, people, type PersonKey } from '../db/fixture';
import { reset } from '../db/seed';
import { HOST, instance, type Instance, type Kind, ORIGIN, PG_PORT, type Side, SIDES } from '../stack/env';
import { execApp, flushRedis } from '../stack/stack';
import { makeDeterministic } from './determinism';
import { masks } from './masks';

const screenshotStylePath = path.join(import.meta.dirname, 'screenshot.css');
const screenshotStyle = fs.readFileSync(screenshotStylePath, 'utf8');

interface Backend {
    instance: Instance;
    browser: Browser;
    db: Client;
}

export const VIEWPORTS = {
    desktop: { width: 1200, height: 900 },
    tablet: { width: 768, height: 1024 },
    mobile: { width: 400, height: 800 },
};

export interface Options {
    colorScheme: 'light' | 'dark';
    viewport: { width: number; height: number };
}

/** Everything a render can still be waiting for once the app is interactive */
const nextFrames = (page: Page) =>
    page.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))));

async function settle(page: Page) {
    await page.waitForLoadState('networkidle');
    await page.waitForFunction(() =>
        [...document.querySelectorAll('[data-v-app], #app')].some((el) => (el as { __vue_app__?: unknown }).__vue_app__),
    );
    await page.evaluate(async () => {
        const images = [...document.images];
        for (const image of images) image.loading = 'eager';
        await document.fonts.ready;
        await Promise.all(
            images.filter((image) => image.getClientRects().length > 0).map((image) => image.decode().catch(() => {})),
        );
    });
    // The display name field is focused on load, by an `autofocus` that races hydration in the live app
    await page.evaluate(() => {
        if (document.activeElement?.id === 'name') (document.activeElement as HTMLElement).blur();
    });
    await nextFrames(page);

    // Chart.js times its animations with Date.now(), so under the pinned clock they would never finish
    if (await page.locator('canvas').count()) {
        await page.clock.setFixedTime(new Date(NOW.getTime() + 10_000));
        await nextFrames(page);
        await page.clock.setFixedTime(NOW);
    }
}

function postJson(port: number, requestPath: string, body: unknown, headers: Record<string, string>) {
    return new Promise<{ status: number; body: string }>((resolve, reject) => {
        const payload = JSON.stringify(body);
        const request = http.request(
            {
                host: '127.0.0.1',
                port,
                path: requestPath,
                method: 'POST',
                headers: {
                    Host: HOST,
                    Accept: 'application/json',
                    'Content-Type': 'application/json',
                    'Content-Length': Buffer.byteLength(payload),
                    ...headers,
                },
            },
            (response) => {
                let text = '';
                response.setEncoding('utf8');
                response.on('data', (chunk) => (text += chunk));
                response.on('end', () => resolve({ status: response.statusCode ?? 0, body: text }));
            },
        );
        request.on('error', reject);
        request.end(payload);
    });
}

/** Picks the last option of a closed combobox. By keyboard: its list is virtual and moves while it opens, so clicks on it miss. */
export async function pickLastOption(input: Locator, label: string) {
    await input.click();
    await input.press('End');
    await input.press('Enter');
    await expect(input).toHaveValue(label);
    await input.blur();
}

export class Pair {
    constructor(
        private readonly backends: Record<Side, Backend>,
        readonly pages: Record<Side, Page>,
        private readonly contexts: Record<Side, BrowserContext>,
        private readonly testId: string,
    ) {}

    /** Runs the same steps against both apps at once. A failure names the app it happened on. */
    async both(steps: (page: Page, side: Side) => Promise<unknown>) {
        const results = await Promise.allSettled(SIDES.map((side) => steps(this.pages[side], side)));
        const failures = results.flatMap((result, i) =>
            result.status === 'rejected'
                ? [`[${SIDES[i]}: ${this.backends[SIDES[i]].instance.kind}] ${result.reason instanceof Error ? result.reason.stack : result.reason}`]
                : [],
        );
        if (failures.length > 0) throw new Error(failures.join('\n\n'));
    }

    async visit(urlPath: string) {
        await this.both(async (page) => {
            await page.goto(ORIGIN + urlPath);
            await settle(page);
        });
    }

    /** Runs a read on both databases and asserts that each holds `expected` */
    async stored(sql: string | ((kind: Kind) => string), expected: unknown[]) {
        for (const side of SIDES) {
            const { db, instance } = this.backends[side];
            const query = typeof sql === 'string' ? sql : sql(instance.kind);
            expect((await db.query(query)).rows, `stored by ${instance.kind}`).toEqual(expected);
        }
    }

    /** Runs a read on both databases and asserts that they answer the same */
    async storedAlike(sql: string) {
        const [a, b] = await Promise.all(SIDES.map((side) => this.backends[side].db.query(sql)));
        expect(b.rows).toEqual(a.rows);
    }

    /** Where one app listens, for requests that are not made by a browser */
    address(side: Side) {
        return { host: '127.0.0.1', port: this.backends[side].instance.port, headers: { Host: HOST } };
    }

    /** The cookies of one app's browser context, for a non-browser request with the same session */
    async cookieHeader(side: Side) {
        const cookies = await this.contexts[side].cookies(ORIGIN);

        return cookies.map((cookie) => `${cookie.name}=${cookie.value}`).join('; ');
    }

    /**
     * Replaces one app's cookies with the other's, which is what a browser sends once the domain moves from one to the other.
     * Returns the names of what was carried over.
     */
    async carryCookies(from: Side, to: Side) {
        const cookies = await this.contexts[from].cookies(ORIGIN);
        await this.contexts[to].clearCookies();
        await this.contexts[to].addCookies(cookies);

        return cookies.map((cookie) => cookie.name);
    }

    /** The names of the cookies one app's browser holds */
    async cookieNames(side: Side) {
        return (await this.contexts[side].cookies(ORIGIN)).map((cookie) => cookie.name);
    }

    /** Runs the same statement on both databases, to set a test up */
    async execute(sql: string) {
        await Promise.all(SIDES.map((side) => this.backends[side].db.query(sql)));
    }

    kind(side: Side) {
        return this.backends[side].instance.kind;
    }

    /** A GET against one app, without a browser and without following redirects */
    get(side: Side, urlPath: string, headers: Record<string, string> = {}) {
        return new Promise<{ status: number; location: string | undefined; body: string; headers: http.IncomingHttpHeaders }>((resolve, reject) => {
            http.get(
                { host: '127.0.0.1', port: this.backends[side].instance.port, path: urlPath, headers: { Host: HOST, ...headers } },
                (response) => {
                    let body = '';
                    response.setEncoding('utf8');
                    response.on('data', (chunk) => (body += chunk));
                    response.on('end', () =>
                        resolve({
                            status: response.statusCode ?? 0,
                            location: response.headers.location,
                            body,
                            headers: response.headers,
                        }),
                    );
                },
            ).on('error', reject);
        });
    }

    /** Makes a request from one of the app's browser pages, with that page's cookies */
    async getInBrowser(side: Side, urlPath: string, headers: Record<string, string> = {}) {
        return this.pages[side].evaluate(
            async ({ urlPath, headers }) => {
                const response = await fetch(urlPath, { headers: { Accept: 'application/json', ...headers } });
                const text = await response.text();
                let body: unknown = text;
                try {
                    body = JSON.parse(text);
                } catch {
                    // not JSON
                }

                return { status: response.status, body };
            },
            { urlPath, headers },
        );
    }

    /** Clicks a form's submit button and waits until the write and the page it redirects to are done */
    async submit(button: (page: Page) => Locator) {
        await this.both(async (page) => {
            const written = page.waitForResponse((response) => !['GET', 'HEAD'].includes(response.request().method()));
            await button(page).click();
            expect((await written).status()).toBeLessThan(400);
            await page.waitForLoadState('networkidle');
        });
    }

    async reload() {
        await this.both(async (page) => {
            await page.reload();
            await settle(page);
        });
    }

    /** Screenshots both apps and fails (softly, so later checkpoints still run) unless they look the same */
    async checkpoint(name: string, { fullPage = false } = {}) {
        await base.step(`checkpoint: ${name}`, async () => {
            const viewports: [Page, { width: number; height: number }][] = [];
            await this.both(async (page) => {
                await settle(page);
                const viewport = page.viewportSize();
                if (fullPage && viewport && (await page.locator('canvas').count())) {
                    // A full-page shot resizes the viewport as it is taken, and Chart.js would be caught redrawing
                    viewports.push([page, viewport]);
                    const height = await page.evaluate(() => document.documentElement.scrollHeight);
                    await page.setViewportSize({ width: viewport.width, height });
                    await settle(page);
                }
                await page.mouse.move(0, 0);
                // Fixed elements land wherever the viewport was, and filling in a form scrolls it
                if (fullPage) await page.evaluate(() => window.scrollTo({ top: 0, behavior: 'instant' }));
            });

            const options = (page: Page) => ({
                fullPage,
                animations: 'disabled' as const,
                caret: 'hide' as const,
                scale: 'css' as const,
                style: screenshotStyle,
                mask: masks.map(({ selector }) => page.locator(selector)),
            });
            // TEMPORARY: the settings page is sometimes 2px taller on one side; remove once explained
            const measure = async (when: string) => {
                if (name !== 'settings') return;
                for (const [side, page] of Object.entries(this.pages)) {
                    const found = await page.evaluate(() => {
                        const lowest = [...document.querySelectorAll('*')]
                            .map((element) => {
                                const box = element.getBoundingClientRect();
                                const style = getComputedStyle(element);
                                const tag = `${element.tagName.toLowerCase()}.${element.getAttribute('class') ?? ''}`;
                                return { tag, bottom: box.bottom + window.scrollY, height: box.height, position: style.position, visibility: style.visibility };
                            })
                            .filter((entry) => entry.height > 0)
                            .sort((x, y) => y.bottom - x.bottom)
                            .slice(0, 14);
                        const fonts = [...document.fonts].filter((font) => font.status === 'loaded').map((font) => `${font.family} ${font.weight}`);
                        return { scrollHeight: document.documentElement.scrollHeight, body: document.body.getBoundingClientRect().height, lowest, fonts };
                    });
                    console.log(`DIAG ${this.testId} ${when} ${side} ${JSON.stringify(found)}`);
                }
            };
            await measure('before');
            const file = `${this.testId}-${name}.png`;
            const reference = base.info().snapshotPath(file, { kind: 'screenshot' });
            const shot = await this.pages.a.screenshot(options(this.pages.a));
            await fs.promises.mkdir(path.dirname(reference), { recursive: true });
            await fs.promises.writeFile(reference, shot);

            const { a, b } = this.backends;
            await expect
                .soft(this.pages.b, `"${name}" differs between ${a.instance.kind} and ${b.instance.kind}`)
                .toHaveScreenshot(file, {
                    ...options(this.pages.b),
                    stylePath: screenshotStylePath,
                    maxDiffPixels: 0,
                    threshold: 0.1,
                });
            await measure('after');
            await Promise.all(viewports.map(([page, viewport]) => page.setViewportSize(viewport)));
        });
    }

    /** Signs in on both apps the way the Discord bot's users do: a signed link the app mints for its bot */
    async loginAs(key: PersonKey, locale = 'en') {
        const account = people[key].discord[0];
        await this.both(async (page, side) => {
            const response = await postJson(
                this.backends[side].instance.port,
                `/api/login-link/${account.id}/${locale}`,
                { name: account.name, display_name: account.displayName, discriminator: Number(account.discriminator) },
                { Authorization: `Bearer 1|${BOT_SECRET}` },
            );
            expect(response.status, `login link: ${response.body}`).toBe(200);
            await page.goto((JSON.parse(response.body) as { loginUrl: string }).loginUrl);
            // Apps that ask before the link logs anyone in have a button to press first
            const confirm = page.locator('form[method="post" i] button[type="submit"]');
            if (await confirm.count()) {
                await confirm.click();
            }
            await page.waitForURL((url) => !url.pathname.startsWith('/bot-login'));
            await settle(page);
        });
    }

    async readOnly(on: boolean) {
        const state = on ? 'on' : 'off';
        await Promise.all(
            SIDES.map((side) => {
                const { instance: i } = this.backends[side];

                return execApp(i, i.kind === 'php' ? ['php', 'artisan', 'app:readonly', state] : ['/app/sledgehammertime', 'readonly', state]);
            }),
        );
    }

    async close() {
        await Promise.all(SIDES.map((side) => this.contexts[side].close()));
    }
}

export const test = base.extend<Options & { pair: Pair }, { backends: Record<Side, Backend> }>({
    colorScheme: ['dark', { option: true }],
    viewport: [VIEWPORTS.desktop, { option: true }],

    backends: [
        async ({}, use, workerInfo) => {
            const backends = {} as Record<Side, Backend>;
            for (const side of SIDES) {
                const i = instance(workerInfo.parallelIndex, side);
                const db = new Client({ host: '127.0.0.1', port: PG_PORT, user: 'postgres', database: i.database });
                await db.connect();
                const browser = await chromium.launch({
                    args: [
                        `--host-resolver-rules=MAP ${HOST}:80 127.0.0.1:${i.port}`,
                        '--font-render-hinting=none',
                        '--disable-lcd-text',
                        '--force-color-profile=srgb',
                        '--disable-gpu',
                    ],
                });
                backends[side] = { instance: i, browser, db };
            }
            await use(backends);
            for (const { browser, db } of Object.values(backends)) {
                await browser.close();
                await db.end();
            }
        },
        { scope: 'worker' },
    ],

    pair: async ({ backends, colorScheme, viewport }, use, testInfo) => {
        const pages = {} as Record<Side, Page>;
        const contexts = {} as Record<Side, BrowserContext>;
        for (const side of SIDES) {
            const { instance: i, browser, db } = backends[side];
            await reset(db);
            if (i.kind === 'php') await flushRedis(i);
            contexts[side] = await browser.newContext({
                viewport,
                colorScheme,
                locale: 'en-US',
                timezoneId: 'UTC',
                reducedMotion: 'reduce',
                deviceScaleFactor: 1,
            });
            contexts[side].setDefaultTimeout(20_000);
            await makeDeterministic(contexts[side], backends[side].instance.port);
            pages[side] = await contexts[side].newPage();
        }

        const pair = new Pair(backends, pages, contexts, testInfo.testId);
        await use(pair);
        await pair.close();
    },
});

export { expect };
