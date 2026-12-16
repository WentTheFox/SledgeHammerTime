import { people } from '../db/fixture';
import { expect, pickLastOption, test } from '../support/pair';

test.describe('bot settings', () => {
    const id = people.multi.discord[0].id;
    // Through jsonb, because PHP escapes the slash in a timezone name
    const settings = `SELECT setting, value::jsonb::text AS value FROM settings WHERE discord_user_id = ${id} ORDER BY setting`;

    test.beforeEach(async ({ pair }) => {
        await pair.loginAs('multi');
        await pair.visit('/en/settings');
    });

    test('toggles, format and columns are saved', async ({ pair }) => {
        await pair.both(async (page) => {
            const form = page.locator('form', { has: page.locator(`#ephemeral-${id}`) });
            await form.locator(`#ephemeral-${id}`).evaluate((el: HTMLInputElement) => el.click());
            await form.locator(`#telemetry-${id}`).evaluate((el: HTMLInputElement) => el.click());
            await form.locator('select[name=columns]').selectOption('preview');
            await pickLastOption(form.locator('input[name=format]'), 'Long time');
        });
        await pair.checkpoint('edited', { fullPage: true });

        await pair.submit((page) => page.locator('form', { has: page.locator(`#ephemeral-${id}`) }).locator('#update-settings'));
        await pair.stored(settings, [
            { setting: 'boldPreview', value: 'true' },
            { setting: 'columns', value: '"preview"' },
            { setting: 'ephemeral', value: 'true' },
            { setting: 'format', value: '"T"' },
            { setting: 'header', value: 'false' },
            { setting: 'telemetry', value: 'false' },
            { setting: 'timezone', value: '"Europe/Budapest"' },
        ]);

        await pair.reload();
        await pair.checkpoint('reloaded', { fullPage: true });
    });

    test('the format options', async ({ pair }) => {
        await pair.both((page) => page.locator(`#format-${id}`).click());
        await pair.checkpoint('format-options');
    });

    test('a UTC offset picked in the timezone popup is saved', async ({ pair }) => {
        await pair.both(async (page) => {
            const form = page.locator('form', { has: page.locator(`#ephemeral-${id}`) });
            await form.locator('input.input-field').first().click();
            const popup = page.getByTestId('timezone-picker-popup').filter({ visible: true });
            await popup.locator('#mode-offset').evaluate((el: HTMLInputElement) => el.click());
            await popup.locator('input[type=number]').first().fill('5');
            await popup.locator('input[type=number]').nth(1).fill('30');
            await popup.locator('button[type=submit]').click();
            await expect(popup).toBeHidden();
        });
        await pair.checkpoint('offset-picked', { fullPage: true });

        await pair.submit((page) => page.locator('form', { has: page.locator(`#ephemeral-${id}`) }).locator('#update-settings'));
        await pair.reload();
        await pair.checkpoint('offset-saved', { fullPage: true });
    });

    test('advanced defaults are saved', async ({ pair }) => {
        await pair.both(async (page) => {
            const form = page.locator('form', { has: page.locator(`#ephemeral-${id}`) });
            await form.getByRole('button', { name: 'Advanced settings' }).click();
            await form.locator('input[name=defaultAtHour]').fill('9');
            await form.locator('input[name=defaultAtMinute]').fill('45');
        });
        await pair.checkpoint('advanced-edited', { fullPage: true });

        await pair.submit((page) => page.locator('form', { has: page.locator(`#ephemeral-${id}`) }).locator('#update-settings'));
        await pair.stored(
            `SELECT setting, value::text FROM settings WHERE discord_user_id = ${id} AND setting IN ('defaultAtHour', 'defaultAtMinute') ORDER BY setting`,
            [
                { setting: 'defaultAtHour', value: '9' },
                { setting: 'defaultAtMinute', value: '45' },
            ],
        );
    });
});

test.describe('profile', () => {
    test.beforeEach(async ({ pair }) => {
        await pair.loginAs('plain');
        await pair.visit('/en/profile');
    });

    test('the display name is saved', async ({ pair }) => {
        await pair.both((page) => page.locator('#name').fill('Renamed Pat'));
        await pair.submit((page) => page.locator('form', { has: page.locator('#name') }).locator('button[type=submit]'));
        await pair.stored(`SELECT name FROM users WHERE name LIKE '%Pat'`, [{ name: 'Renamed Pat' }]);

        await pair.reload();
        await pair.checkpoint('renamed', { fullPage: true });
    });

    test('formats hidden on the profile are gone from the home page', async ({ pair }) => {
        await pair.both(async (page) => {
            for (const format of ['D', 'R']) {
                await page.locator(`input[type=checkbox][value="${format}"]`).evaluate((el: HTMLInputElement) => el.click());
            }
        });
        await pair.submit((page) => page.locator('form', { has: page.locator('#name') }).locator('button[type=submit]'));

        await pair.visit('/en');
        await pair.both(async (page) => {
            await expect(page.getByTestId('timestamp-row-d')).toBeVisible();
            await expect(page.getByTestId('timestamp-row-D')).toBeHidden();
            await expect(page.getByTestId('timestamp-row-R')).toBeHidden();
        });
        await pair.checkpoint('home-with-hidden-formats');
    });
});

test.describe('home formats', () => {
    test.beforeEach(async ({ pair }) => {
        await pair.visit('/en');
        await pair.both((page) => page.getByTestId('timestamp-table-edit-button').click());
    });

    test('rows are reordered by dragging, survive a reload and can be reset', async ({ pair }) => {
        await pair.checkpoint('edit-mode');

        await pair.both(async (page) => {
            await page.getByTestId('timestamp-row-t').dragTo(page.getByTestId('timestamp-row-d'), { targetPosition: { x: 200, y: 4 } });
            await expect(page.locator('.timestamp-table tbody tr').first()).toHaveAttribute('data-testid', 'timestamp-row-t');
        });
        await pair.checkpoint('reordered');

        await pair.reload();
        await pair.both((page) => expect(page.locator('.timestamp-table tbody tr').first()).toHaveAttribute('data-testid', 'timestamp-row-t'));
        await pair.checkpoint('reordered-after-reload');

        await pair.both(async (page) => {
            await page.getByTestId('timestamp-table-reset-button').click();
            await expect(page.locator('.timestamp-table tbody tr').first()).toHaveAttribute('data-testid', 'timestamp-row-d');
        });
        await pair.checkpoint('reset');
    });

    test('a row hidden in edit mode stays hidden after a reload', async ({ pair }) => {
        await pair.both((page) => page.getByTestId('timestamp-row-D').locator('button').last().click());
        await pair.checkpoint('row-marked-hidden');

        await pair.reload();
        await pair.both((page) => expect(page.getByTestId('timestamp-row-D')).toBeHidden());
        await pair.checkpoint('row-hidden-after-reload');
    });
});
