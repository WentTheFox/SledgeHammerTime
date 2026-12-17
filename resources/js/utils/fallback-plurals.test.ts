import { I18n } from 'laravel-vue-i18n';
import { describe, expect, it } from 'vitest';
import { transChoiceWithFallback } from './fallback-plurals';

const english = 'the last day|the last :count days';

function translate(lang: string, message: string, count: number) {
  const i18n = new I18n({ lang, resolve: () => ({}) }) as unknown as Parameters<typeof transChoiceWithFallback>[0] & {
    activeMessages: Record<string, string>;
    options: { lang: string };
  };
  i18n.fallbackMessages.window = english;
  i18n.activeMessages.window = message;
  i18n.options.lang = lang;

  return transChoiceWithFallback(i18n, 'window', count);
}

describe('transChoiceWithFallback', () => {
  it.each([
    ['ar', 180, 'the last 180 days'],
    ['ar', 12, 'the last 12 days'],
    ['ar', 1, 'the last day'],
    ['ja', 48, 'the last 48 days'],
    ['cy', 2, 'the last 2 days'],
  ])('uses English forms for an untranslated message in %s with %i', (lang, count, expected) => {
    expect(translate(lang, english, count)).toBe(expected);
  });

  it('leaves a translated message to the rules of its language', () => {
    expect(translate('ru', 'день|:count дня|:count дней', 2)).toBe('2 дня');
    expect(translate('ru', 'день|:count дня|:count дней', 5)).toBe('5 дней');
  });
});
