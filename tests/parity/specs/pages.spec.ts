import { VIEWPORTS, test } from '../support/pair';

const pages = {
    home: '',
    app: '/app',
    api: '/api',
    'add-bot': '/add-bot',
    legal: '/legal',
    design: '/design',
    analytics: '/analytics',
    'not-found': '/this-page-does-not-exist',
};

for (const colorScheme of ['dark', 'light'] as const) {
    for (const [size, viewport] of Object.entries(VIEWPORTS)) {
        test.describe(`en, ${colorScheme}, ${size}`, () => {
            test.use({ colorScheme, viewport });

            for (const [name, path] of Object.entries(pages)) {
                test(name, async ({ pair }) => {
                    await pair.visit(`/en${path}`);
                    await pair.checkpoint(name, { fullPage: true });
                });
            }
        });
    }
}

// Pages with strings that were corrected for the Rust app and are not deployed to the live one yet
const awaitingTranslations: Record<string, string[]> = {
    hu: ['home', 'app', 'api', 'legal', 'design', 'analytics', 'not-found'],
    ar: ['home', 'app', 'api', 'legal', 'design', 'analytics', 'not-found'],
    ja: ['api', 'legal'],
};

// A translated page per script family: accented Latin, right to left, CJK
for (const locale of ['hu', 'ar', 'ja']) {
    test.describe(locale, () => {
        for (const [name, path] of Object.entries(pages)) {
            test(name, async ({ pair }) => {
                test.fail(awaitingTranslations[locale].includes(name), 'KNOWN_DIFFERENCES.md: waiting for a deploy of main');
                await pair.visit(`/${locale}${path}`);
                await pair.checkpoint(name, { fullPage: true });
            });
        }
    });
}

for (const [name, path] of Object.entries({ profile: '/profile', settings: '/settings', api: '/api' })) {
    for (const person of ['plain', 'multi', 'translator', 'keys'] as const) {
        test(`${name}, signed in as ${person}`, async ({ pair }) => {
            await pair.loginAs(person);
            await pair.visit(`/en${path}`);
            await pair.checkpoint(name, { fullPage: true });
        });
    }
}
