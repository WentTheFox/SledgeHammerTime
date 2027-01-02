import type { Page } from '@playwright/test';
import { expect, pickLastOption, test } from '../support/pair';

const section = (page: Page, language: string) => page.locator('.card-forms-section', { hasText: `(${language})` });
const click = (el: HTMLElement) => el.click();
const editForm = (page: Page, language: string) =>
    section(page, language).locator('form', { has: page.locator('input[id^="displayName-"]') });
const copyForm = (page: Page, language: string) =>
    section(page, language).locator('form').filter({ hasNot: page.locator('input[id^="displayName-"]') });

const overrides = `SELECT language_code, display_name, url, hide FROM translation_credit_overrides ORDER BY language_code`;
const proposals = `SELECT language_code, display_name, url, rejected_at IS NOT NULL AS rejected
    FROM translation_credit_override_proposals ORDER BY language_code`;

const approvedHu = { language_code: 'hu', display_name: 'Toby the Translator', url: 'https://toby.example', hide: false };
const pendingDe = { language_code: 'de', display_name: 'Tobias', url: 'https://toby.example/de', rejected: false };
const rejectedJa = { language_code: 'ja', display_name: 'トビー', url: null, rejected: true };

test.describe('translation credits', () => {
    test.beforeEach(async ({ pair }) => {
        await pair.loginAs('translator');
        await pair.visit('/en/profile');
    });

    test('a change to approved values is submitted for review', async ({ pair }) => {
        await pair.both((page) => section(page, 'hu').locator('input[id^="displayName-"]').fill('Toby the Great'));
        await pair.checkpoint('edited', { fullPage: true });

        await pair.submit((page) => editForm(page, 'hu').locator('button[type=submit]'));
        await pair.stored(overrides, [approvedHu]);
        await pair.stored(proposals, [
            pendingDe,
            { language_code: 'hu', display_name: 'Toby the Great', url: 'https://toby.example', rejected: false },
            rejectedJa,
        ]);

        await pair.reload();
        await pair.checkpoint('in-review', { fullPage: true });
    });

    test('hiding the credit needs no review', async ({ pair }) => {
        await pair.both((page) => section(page, 'hu').locator('input[id$="-hidden"]').evaluate(click));
        await pair.submit((page) => editForm(page, 'hu').locator('button[type=submit]'));
        await pair.stored(overrides, [{ ...approvedHu, hide: true }]);
        await pair.stored(proposals, [pendingDe, rejectedJa]);

        await pair.reload();
        await pair.checkpoint('hidden', { fullPage: true });
    });

    test('a pending proposal is withdrawn', async ({ pair }) => {
        await pair.submit((page) => section(page, 'de').getByRole('button', { name: 'Cancel changes' }));
        await pair.stored(proposals, [rejectedJa]);

        await pair.reload();
        await pair.checkpoint('withdrawn', { fullPage: true });
    });

    test('a rejected proposal is resubmitted', async ({ pair }) => {
        await pair.both((page) => section(page, 'ja').locator('input[id^="displayName-"]').fill('Toby'));
        await pair.submit((page) => editForm(page, 'ja').locator('button[type=submit]'));
        await pair.stored(proposals, [pendingDe, { ...rejectedJa, display_name: 'Toby', rejected: false }]);

        await pair.reload();
        await pair.checkpoint('resubmitted', { fullPage: true });
    });

    test('credit is copied from another language', async ({ pair }) => {
        await pair.both(async (page) => {
            const ja = section(page, 'ja');
            await ja.locator('input[id$="-copy"]').evaluate(click);
            await pickLastOption(copyForm(page, 'ja').locator('.form-select-input'), 'Magyar');
        });
        await pair.checkpoint('copy-selected', { fullPage: true });

        await pair.submit((page) => copyForm(page, 'ja').locator('button[type=submit]'));
        await pair.reload();
        await pair.checkpoint('copied', { fullPage: true });
    });

    test('an approved override is removed, after confirming', async ({ pair }) => {
        await pair.both((page) => section(page, 'hu').getByRole('button', { name: 'Remove override' }).click());
        await pair.both((page) => section(page, 'hu').getByRole('button', { name: 'Cancel', exact: true }).click());
        await pair.stored(overrides, [approvedHu]);

        await pair.both((page) => section(page, 'hu').getByRole('button', { name: 'Remove override' }).click());
        await pair.checkpoint('confirming', { fullPage: true });

        await pair.submit((page) => section(page, 'hu').getByRole('button', { name: 'Confirm' }));
        await pair.stored(overrides, []);

        await pair.reload();
        await pair.both((page) => expect(section(page, 'hu').locator('.credit-override-approved-values')).toBeHidden());
        await pair.checkpoint('removed', { fullPage: true });
    });
});
