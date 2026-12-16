import type { Page } from '@playwright/test';
import type { Side } from '../stack/env';
import { expect, type Pair, test } from '../support/pair';

const table = (kind: string) => (kind === 'php' ? 'personal_access_tokens' : 'api_tokens');
const keyNames = (kind: string) => `SELECT name FROM ${table(kind)} WHERE id <> 1 ORDER BY name`;
const item = (page: Page, name: string) => page.locator('.api-keys > *', { hasText: name }).first();

/**
 * Waits for the token shown once after a write, then replaces it on the page: it is random, so it can't be compared. Keys
 * are used against the separate API server, so the apps themselves have nothing to try it on.
 */
async function takeTokens(pair: Pair) {
    const tokens = {} as Record<Side, string>;
    await pair.both(async (page, side) => {
        const shown = page.locator('.copyable-text-data').filter({ hasNotText: /http/ }).first();
        await expect(shown).toBeVisible();
        tokens[side] = (await shown.innerText()).trim();
        await shown.evaluate((el) => {
            el.textContent = 'token-shown-once';
        });
        // The page scrolls the new key into view smoothly; end up in the same place on both
        await page.evaluate(() => window.scrollTo({ top: 0, behavior: 'instant' }));
    });

    return tokens;
}

test.describe('API keys', () => {
    test.beforeEach(async ({ pair }) => {
        await pair.loginAs('keys');
        await pair.visit('/en/api');
    });

    test('a created key is shown once', async ({ pair }) => {
        await pair.both(async (page) => {
            await page.getByText('Create an API key').click();
            await page.locator('#api-key-name input, input#api-key-name').fill('Parity runner');
            await page.locator('select[name=expires_in_days]').selectOption({ index: 0 });
        });
        await pair.checkpoint('create-filled', { fullPage: true });

        await pair.submit((page) => page.locator('#create-api-key'));
        const tokens = await takeTokens(pair);
        await pair.stored(keyNames, [{ name: 'Calendar sync' }, { name: 'Home server' }, { name: 'Parity runner' }]);

        await pair.reload();
        await pair.both((page, side) => expect(page.getByText(tokens[side])).toBeHidden());
        await pair.checkpoint('created', { fullPage: true });
    });

    test('rotating a key replaces its secret', async ({ pair }) => {
        await pair.both(async (page) => {
            const key = item(page, 'Home server');
            await key.getByText('Home server').click();
            await key.getByRole('button', { name: /Rotate/ }).click();
        });
        await pair.checkpoint('confirming-rotate', { fullPage: true });

        const hash = (kind: string) =>
            `SELECT count(*)::int AS count FROM ${table(kind)} WHERE ${kind === 'php' ? 'token' : 'token_hash'} = encode(sha256('parity-key-2'), 'hex')`;
        await pair.stored(hash, [{ count: 1 }]);
        await pair.submit((page) => item(page, 'Home server').getByRole('button', { name: 'Confirm' }));
        await takeTokens(pair);
        await pair.stored(hash, [{ count: 0 }]);
    });

    test('a revoked key is gone', async ({ pair }) => {
        await pair.both(async (page) => {
            const key = item(page, 'Calendar sync');
            await key.getByText('Calendar sync').click();
            await key.getByRole('button', { name: /Revoke/ }).click();
        });
        await pair.checkpoint('confirming-revoke', { fullPage: true });

        await pair.submit((page) => item(page, 'Calendar sync').getByRole('button', { name: 'Confirm' }));
        await pair.stored(keyNames, [{ name: 'Home server' }]);

        await pair.reload();
        await pair.checkpoint('revoked', { fullPage: true });
    });
});
