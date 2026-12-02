import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { IntlMessageFormat } from 'intl-messageformat';
import { describe, expect, it } from 'vite-plus/test';
import type { Messages } from './i18n';

const langDirectory = join(import.meta.dirname, '../../lang');

function* strings(node: string | Messages, path: string): Generator<[string, string]> {
    if (typeof node === 'string') {
        yield [path, node];
        return;
    }

    for (const [key, child] of Object.entries(node)) {
        yield* strings(child, path ? `${path}.${key}` : key);
    }
}

const files = readdirSync(langDirectory, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .flatMap((locale) =>
        readdirSync(join(langDirectory, locale.name))
            .filter((file) => file.endsWith('.json'))
            .map((file) => ({ locale: locale.name, file })),
    );

describe('translation files', () => {
    it('exist', () => {
        expect(files.length).toBeGreaterThan(0);
    });

    it.each(files)('$locale/$file contains only valid ICU messages', ({ locale, file }) => {
        const messages = JSON.parse(readFileSync(join(langDirectory, locale, file), 'utf8')) as Messages;
        const invalid: string[] = [];

        for (const [path, message] of strings(messages, '')) {
            try {
                new IntlMessageFormat(message, locale.replace('_', '-'));
            } catch (error) {
                invalid.push(`${path}: ${(error as Error).message.split('\n')[0]}`);
            }
        }

        expect(invalid).toEqual([]);
    });
});
