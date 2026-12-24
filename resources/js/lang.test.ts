import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { findInvalidMessages } from '@went.tf/laravel-rust-i18n';
import { describe, expect, it } from 'vite-plus/test';

const langDirectory = join(import.meta.dirname, '../../lang');

const files = readdirSync(langDirectory).filter((file) => file.endsWith('.json'));

describe('translation files', () => {
    it('exist', () => {
        expect(files.length).toBeGreaterThan(0);
    });

    it.each(files)('%s contains only valid messages', (file) => {
        const messages = JSON.parse(readFileSync(join(langDirectory, file), 'utf8')) as Record<string, unknown>;
        expect(findInvalidMessages(messages)).toEqual([]);
    });
});
