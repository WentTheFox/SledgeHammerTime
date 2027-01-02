import { config as dotenvConfig } from 'dotenv';
import { promises as fs } from 'fs';
import path from 'path';
import tls from 'tls';
import localeConfig from '../lang/config.json' with { type: 'json' };
import { HttpResult, requestJson } from '../resources/js/utils/http';
import { IndexedReportData, NormalizedCredits } from '../resources/js/utils/crowdin';
import {
  AvailableLanguage,
  LatestLanguageConfigType,
} from '../resources/js/utils/language-settings';
import { getTranslatorIds, normalizeCredit } from '../resources/js/utils/translation';
import { migrateLanguageConfig } from './helpers/migrate-language-config';
import { withExponentialBackoff } from './helpers/with-exponential-backoff';

dotenvConfig({ quiet: true });

const markerString = '### Credits';
const readmeFolder = path.join(import.meta.dirname, '..');
const readmePath = path.join(readmeFolder, 'README.md');

const mapCreditToString = (credit: NormalizedCredits) => {
  const escapedDisplayName = credit.displayName.replace(/(^_|_$|_\s)/g, '\\$1');
  return `[${escapedDisplayName}](${credit.url})`;
};

/* eslint-disable no-console */

void (async () => {
  const appUrl = process.env.APP_URL;
  if (!appUrl) {
    console.warn('Missing APP_URL, skipping translation credits generation.');
    return;
  }

  const appConsoleUserToken = process.env.APP_CONSOLE_USER_TOKEN;
  if (!appConsoleUserToken) {
    console.warn('Missing APP_CONSOLE_USER_TOKEN, skipping translation credits generation.');
    return;
  }

  const bypassCache = process.argv.includes('--force');

  const caCertPath = process.env.APP_CA_CERT_PATH;
  if (caCertPath) {
    tls.setDefaultCACertificates([...tls.getCACertificates('default'), await fs.readFile(caCertPath, 'utf8')]);
  }
  const apiRequest = <T>(method: 'GET' | 'POST', uri: string): Promise<HttpResult<T>> =>
    requestJson<T>(appUrl.replace(/\/+$/, '') + uri, {
      method,
      headers: { Authorization: `Bearer ${appConsoleUserToken}` },
    });

  console.info('Reading README file…');
  const readmeText = await fs.readFile(readmePath, 'utf8');

  console.info('Finding marker text…');
  const markerIndex = readmeText.indexOf(markerString);
  if (markerIndex === -1) {
    throw new Error(`Marker "${markerString}" not found in ${readmePath}`);
  }
  const readmeTextBeforeMarker = readmeText.substring(0, markerIndex);

  if (bypassCache) {
    console.info('Triggering translator import with cache bypass…');
    const importResult = await withExponentialBackoff(
      () => apiRequest<{
        created: number;
        updated: number;
        skipped: number
      }>('POST', '/api/import-crowdin-translators?force=true'),
      'Import Crowdin Translators',
    );
    console.info(`Import completed: ${importResult.data.created} created, ${importResult.data.updated} updated, ${importResult.data.skipped} skipped`);
  }

  console.info('Fetching translator data from API…');
  const translatorCreditsResponse = await withExponentialBackoff(
    () => apiRequest<IndexedReportData>('GET', '/api/crowdin-translator-credits'),
    'Get Translator Credits',
  );
  const rawReportData = translatorCreditsResponse.data;

  // Remap language codes from Crowdin locale codes to app locale keys.
  // Primary mapping is derived from crowdinLocale in config (e.g. 'sv-SE' → 'sv').
  // Additional hardcoded entries cover cases not expressible via crowdinLocale.
  const crowdinLocaleToAppLocale: Record<string, string> = {
    'no': 'nb',      // Crowdin uses 'no' for Norwegian; app uses 'nb'
    'ur-PK': 'ur',   // Crowdin uses 'ur-PK' for Urdu; app uses 'ur'
  };
  for (const [locale, cfg] of Object.entries(localeConfig.languages) as [AvailableLanguage, LatestLanguageConfigType][]) {
    if (cfg.crowdinLocale) {
      crowdinLocaleToAppLocale[cfg.crowdinLocale] = locale;
    }
  }
  // Merge all Crowdin language entries into the correct app locale key.
  // Multiple Crowdin codes can map to the same app locale (e.g. 'no' and 'nb' both → 'nb'),
  // so translatorIds are deduplicated across them.
  const remappedLanguages: IndexedReportData['languages'] = {};
  for (const [langCode, langData] of Object.entries(rawReportData.languages)) {
    if (!langData) continue;
    const appLocale = crowdinLocaleToAppLocale[langCode] ?? langCode;
    const existing = remappedLanguages[appLocale];
    if (existing) {
      const merged = new Set([...existing.translatorIds, ...(langData.translatorIds ?? [])]);
      remappedLanguages[appLocale] = {
        ...existing,
        translatorIds: Array.from(merged),
        // Carry progress from langData if existing doesn't have it yet
        ...(!existing.progress && langData.progress ? { progress: langData.progress } : {}),
        // Merge overrides from both entries; existing (current project) takes precedence over langData
        overrides: { ...(langData.overrides ?? {}), ...(existing.overrides ?? {}) },
      };
    } else {
      remappedLanguages[appLocale] = langData;
    }
  }
  const indexedReportData: IndexedReportData = { ...rawReportData, languages: remappedLanguages };
  const localesConfigPath = path.join(readmeFolder, 'lang', 'config.json');
  await migrateLanguageConfig(localesConfigPath);

  console.info('Generating credits text…');
  const creditsText = [markerString, ''];
  const sortedConfigs = (Object.entries(localeConfig.languages) as [AvailableLanguage, LatestLanguageConfigType][]).sort(
    ([, { name: c1Name }], [, { name: c2Name }]) => c1Name.localeCompare(c2Name),
  );
  sortedConfigs.forEach(([locale, config]) => {
    const localeReportData = indexedReportData.languages[locale];
    const languageString = `- ${config.emoji ? `${config.emoji} ` : ''}${config.name}`;
    const translatorIds = getTranslatorIds(localeReportData);
    if (translatorIds.length > 0) {
      const creditOverrides = indexedReportData.languages[locale]?.overrides ?? {};
      const sortedCredits = translatorIds
        .map((crowdinId) => normalizeCredit(crowdinId, creditOverrides, indexedReportData))
        .filter((credit): credit is NormalizedCredits => credit !== null)
        .sort((cr1, cr2) => cr1.displayName.localeCompare(cr2.displayName));
      const creditCount = sortedCredits.length;
      switch (creditCount) {
        case 0:
          // No credits, omit language from README (primarily for included languages)
          break;
        case 1:
          creditsText.push(`${languageString}: ${mapCreditToString(sortedCredits[0])}`);
          break;
        default: {
          creditsText.push(languageString);

          sortedCredits.forEach((credit) => {
            creditsText.push(`  - ${mapCreditToString(credit)}`);
          });
        }
      }
    }
  });
  const finalReadme = `${readmeTextBeforeMarker + creditsText.join('\n')}\n`;

  console.info('Writing updated README file…');
  await fs.writeFile(readmePath, finalReadme, 'utf8');

  console.info('README file updated');
})();
