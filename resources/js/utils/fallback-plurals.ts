import { I18n } from 'laravel-vue-i18n';
import type { Plugin } from 'vue';

type Replacements = Record<string, string>;

interface Translator {
  trans(key: string): unknown;
  transChoice(key: string, count: number, replacements: Replacements): string;
  makeReplacements(message: string, replacements: Replacements): string;
  fallbackMessages: Record<string, unknown>;
}

/**
 * An untranslated message is the English text, with English's two plural forms, so picking between them by the rules of the
 * page's language gives the wrong one (Arabic has six forms and would say "the last day" about 180 days).
 */
export function transChoiceWithFallback(i18n: Translator, key: string, count: number, replacements: Replacements = {}):string {
  const english = i18n.fallbackMessages[key];
  if (typeof english === 'string' && i18n.trans(key) === english){
    const forms = english.split('|');
    if (forms.length === 2 && !forms.some(form => /^\s*[{[]/.test(form))){
      return i18n.makeReplacements(forms[count === 1 ? 0 : 1], { ...replacements, count: String(count) });
    }
  }

  return i18n.transChoice(key, count, replacements);
}

/**
 * Has to be installed after `i18nVue`, whose `$tChoice` it replaces
 */
export const fallbackPlurals: Plugin = {
  install(app) {
    app.config.globalProperties.$tChoice = (key: string, count: number, replacements: Replacements = {}) => transChoiceWithFallback(
      I18n.getSharedInstance() as unknown as Translator,
      key,
      count,
      replacements,
    );
  },
};
