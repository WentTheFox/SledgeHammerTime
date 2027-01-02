import { test } from '../support/pair';

test('home, signed out', async ({ pair }) => {
    await pair.visit('/en');
    await pair.checkpoint('home');
});

test('settings, signed in', async ({ pair }) => {
    await pair.loginAs('multi');
    await pair.visit('/en/settings');
    await pair.checkpoint('settings', { fullPage: true });
});
