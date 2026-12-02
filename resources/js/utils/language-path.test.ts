import { describe, expect, it } from 'vitest';
import { pathInLanguage } from './language-path';

const routes = { en: 'en', de: 'de', 'pt-BR': 'pt-BR' };

describe('pathInLanguage', () => {
    it('keeps a translated page when the language changes', () => {
        expect(pathInLanguage('/de/settings', routes, 'fr')).toBe('/fr/settings');
        expect(pathInLanguage('/en/legal?x=1', routes, 'pt-BR')).toBe('/pt-BR/legal');
    });

    it('finds the page on a URL without a language', () => {
        expect(pathInLanguage('/profile', routes, 'de')).toBe('/de/profile');
    });

    it('leads to the home page of the language from the picker or an untranslated page', () => {
        expect(pathInLanguage('/de', routes, 'fr')).toBe('/fr');
        expect(pathInLanguage('/', routes, 'fr')).toBe('/fr');
        expect(pathInLanguage('/status', routes, 'fr')).toBe('/fr');
    });

    it('stays on the page when the language has no route of its own', () => {
        expect(pathInLanguage('/de/settings', routes, undefined)).toBe('/settings');
        expect(pathInLanguage('/de', routes, undefined)).toBe('/');
    });
});
