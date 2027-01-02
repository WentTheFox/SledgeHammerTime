import type { BrowserContext } from '@playwright/test';
import fs from 'node:fs';
import path from 'node:path';
import { NOW } from '../db/fixture';
import { HOST } from '../stack/env';

/** A 1x1 grey PNG, served for every remote image */
const PIXEL = Buffer.from(
    'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNsaGioBwAFhAKATuq4OQAAAABJRU5ErkJggg==',
    'base64',
);

const FONT_PATH = '/__parity-font/';
const FONT_DIR = path.join(import.meta.dirname, '../../../node_modules/@fontsource-variable/montserrat');

/**
 * The PHP app downloads Montserrat from Google Fonts while the Rust app bundles it, and Google does not always answer with the same
 * file. Declared after both apps' own rules, so both families resolve to the bundled files.
 */
function fontFaces() {
    const bundled = fs.readFileSync(path.join(FONT_DIR, 'wght.css'), 'utf8').replaceAll('./files/', FONT_PATH);

    return bundled + bundled.replaceAll("'Montserrat Variable'", "'Montserrat'");
}

function webhookStats() {
    const slot = 5 * 60_000;
    const last = Math.floor(NOW.getTime() / slot) * slot;

    return Array.from({ length: 144 }, (_, i) => {
        const bucket = new Date(last - (143 - i) * slot).toISOString();
        if (i % 12 !== 0) {
            return { bucket, requestCount: 0, errorRate: 0, avgDurationMs: null, medianDurationMs: null, p95DurationMs: null };
        }
        const duration = 120 + ((i * 13) % 70);

        return { bucket, requestCount: 40, errorRate: i % 48 === 0 ? 0.02 : 0, avgDurationMs: duration, medianDurationMs: duration, p95DurationMs: duration + 40 };
    });
}

// Only the Rust app has the switch to the other site. Gone from the start rather than for the screenshot alone: a menu
// places itself against the sidebar as it is when opened.
const RUST_ONLY = '.sidebar .actions-wrapper li:has(.site-switch) { display: none !important; }';

// The Rust app calls this link the legacy website, now that the PHP one it replaced is the old site
const RENAMED = '.useful-link:has(a[href^="https://old.hammertime.cyou"]) { display: none !important; }';

export async function makeDeterministic(context: BrowserContext, port: number) {
    await context.clock.setFixedTime(NOW);
    await context.addInitScript((css) => {
        document.addEventListener('DOMContentLoaded', () => {
            // The PHP app inlines Google's files under the same family name, declared for single weights. Ours, declared for a
            // range, do not reliably take their place, so which file drew a letter was down to timing. Theirs have to go.
            for (const inlined of document.querySelectorAll('style')) {
                if (/font-family:\s*'Montserrat';/.test(inlined.textContent ?? '')) inlined.remove();
            }
            const style = document.createElement('style');
            style.textContent = css;
            document.head.append(style);
        });
    }, fontFaces() + RUST_ONLY + RENAMED);
    await context.addInitScript(() => {
        // Constant rather than seeded: the two apps do not call it the same number of times before a chart is drawn
        Math.random = () => 0.42;

        // Vue tells an event's first listener from its later ones by Date.now(). With the clock pinned that always says the
        // event predates them, and an element with two handlers for one event would only ever run the first.
        for (const type of ['click', 'input', 'change', 'keydown']) {
            window.addEventListener(type, (event) => Object.assign(event, { _vts: Number.MAX_SAFE_INTEGER }), true);
        }
    });

    await context.route(
        (url) => url.hostname !== HOST,
        (route) =>
            route.request().resourceType() === 'image'
                ? route.fulfill({ contentType: 'image/png', body: PIXEL })
                : route.abort(),
    );
    await context.route(
        (url) => url.hostname === HOST && url.pathname.startsWith(FONT_PATH),
        (route) => route.fulfill({ path: path.join(FONT_DIR, 'files', path.basename(new URL(route.request().url()).pathname)) }),
    );
    // The slots of the latency chart end at the server's clock. What each app answers is compared in routes.spec.ts.
    await context.route(
        (url) => url.hostname === HOST && url.pathname === '/frontend/webhook-delivery-stats',
        (route) => route.fulfill({ json: webhookStats() }),
    );
    // Without this the clock offset the picker shows would be the difference between the pinned clock and the server's
    await context.route(
        (url) => url.hostname === HOST && url.pathname === '/frontend/ntp',
        (route) => route.fulfill({ json: { requestTs: NOW.getTime(), responseTs: NOW.getTime() } }),
    );
    // The time the numbers were collected is the server's. One that the browser cannot parse is left alone, so it still shows.
    await context.route(
        (url) => url.hostname === HOST && url.pathname === '/frontend/analytics',
        async (route) => {
            // Sent from Node, where the browser's host mapping does not apply
            const url = new URL(route.request().url());
            url.host = `127.0.0.1:${port}`;
            const response = await route.fetch({ url: url.href, headers: { ...route.request().headers(), host: HOST } });
            const data = await response.json();
            if (!Number.isNaN(Date.parse(data.lastUpdated))) data.lastUpdated = new Date(NOW.getTime() - 3_600_000).toISOString();
            await route.fulfill({ response, json: data });
        },
    );
}
