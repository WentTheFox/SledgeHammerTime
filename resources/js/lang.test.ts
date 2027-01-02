import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { findInvalidMessages } from '@went.tf/laravel-rust-i18n';
import { describe, expect, it } from 'vite-plus/test';

const langDirectory = join(import.meta.dirname, '../../lang');

const files = readdirSync(langDirectory).filter((file) => file.endsWith('.json'));

// Laravel's own lines, which the app's code never shows
const countWithoutPlural = ['(and :count more error)', 'This password reset link will expire in :count minutes.'];

describe('translation files', () => {
    it('exist', () => {
        expect(files.length).toBeGreaterThan(0);
    });

    it.each(files)('%s contains only valid messages', (file) => {
        const messages = JSON.parse(readFileSync(join(langDirectory, file), 'utf8')) as Record<string, unknown>;
        expect(findInvalidMessages(messages)).toEqual([]);
    });

    // Only a plural in the source gives translators plural forms, even when the English wording never changes
    it('declare every English message with a count as a plural', () => {
        const english = JSON.parse(readFileSync(join(langDirectory, 'en.json'), 'utf8')) as Record<string, unknown>;
        const missing = Object.entries(english)
            .filter(
                ([key, message]) =>
                    typeof message === 'string' && /:count/i.test(message) && !countWithoutPlural.includes(key),
            )
            .map(([key]) => key);
        expect(missing).toEqual([]);
    });
});
