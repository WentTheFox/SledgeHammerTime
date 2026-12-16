import { people } from '../db/fixture';
import { expect, test } from '../support/pair';

const usersNamed = (name: string) => `SELECT count(*)::int AS count FROM users WHERE name = '${name}'`;

test.describe('account deletion', () => {
    test('cancelling keeps the account', async ({ pair }) => {
        await pair.loginAs('plain');
        await pair.visit('/en/profile');
        await pair.both((page) => page.getByRole('button', { name: 'Delete Account' }).click());
        await pair.checkpoint('confirming', { fullPage: true });

        await pair.both((page) => page.getByRole('button', { name: 'Cancel', exact: true }).last().click());
        await pair.stored(usersNamed(people.plain.name), [{ count: 1 }]);
    });

    for (const [person, leftovers] of [
        ['plain', null],
        ['translator', 'translation_credit_override_proposals'],
        ['keys', 'api_tokens'],
    ] as const) {
        test(`deleting ${person} removes the account and signs it out`, async ({ pair }) => {
            test.fail(person === 'translator', 'KNOWN_DIFFERENCES.md: translators cannot delete their account in the PHP app');
            await pair.loginAs(person);
            await pair.visit('/en/profile');
            await pair.both((page) => page.getByRole('button', { name: 'Delete Account' }).click());
            await pair.submit((page) => page.getByRole('button', { name: 'Confirm' }).last());

            await pair.stored(usersNamed(people[person].name), [{ count: 0 }]);
            if (leftovers === 'api_tokens') {
                await pair.stored(
                    (kind) =>
                        `SELECT count(*)::int AS count FROM ${kind === 'php' ? 'personal_access_tokens' : 'api_tokens'} WHERE id IN (2, 3)`,
                    [{ count: 0 }],
                );
            } else if (leftovers) {
                await pair.stored(`SELECT count(*)::int AS count FROM ${leftovers}`, [{ count: 0 }]);
            }

            await pair.visit('/en');
            await pair.both((page) => expect(page.locator('.user-menu')).not.toContainText(people[person].name));
        });
    }
});
