import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { type Messages, findInvalidMessages } from '@went.tf/laravel-rust-i18n';
import { describe, expect, it } from 'vite-plus/test';

const langDirectory = join(import.meta.dirname, '../../lang');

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
        expect(findInvalidMessages(locale, messages)).toEqual([]);
    });
});
