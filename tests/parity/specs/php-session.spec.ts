import { people } from '../db/fixture';
import { ORIGIN } from '../stack/env';
import { expect, test } from '../support/pair';

/** Laravel names the cookie that holds a session's data after the session's ID */
const isSessionData = (name: string) => /^[A-Za-z0-9]{40}$/.test(name);

test.describe('a session from the PHP app', () => {
    test('stays signed in on the Rust app', async ({ pair }) => {
        test.skip(pair.kind('a') !== 'php' || pair.kind('b') !== 'rust', 'needs the PHP app and the Rust app side by side');

        await pair.loginAs('plain');
        const carried = await pair.carryCookies('a', 'b');
        const data = carried.filter(isSessionData);
        expect(data, `PHP cookies: ${carried.join(', ')}`).toHaveLength(1);

        const rust = pair.pages.b;
        await rust.goto(`${ORIGIN}/en/profile`);
        await expect(rust.locator('.user-menu')).toContainText(people.plain.name);
        expect(await pair.cookieNames('b'), 'PHP session data left behind').not.toContain(data[0]);

        // From here on it is a session of the Rust app's own
        await rust.reload();
        await expect(rust.locator('.user-menu')).toContainText(people.plain.name);
    });
});
