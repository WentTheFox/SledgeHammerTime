import { BotInfoUsageData, BotInfoUsageFetchOptions, CurrentLanguageData } from '@/injection-keys';
import { PageProps } from '@/types';
import {
  AvailableLanguage,
  FALLBACK_LANGUAGE,
  LANGUAGES,
  LatestLanguageConfigType,
} from '@/utils/language-settings';
import { rangeLimitInput } from '@/utils/time';
import { requestJson } from '@/utils/http';
import { format, subDays } from 'date-fns';
import { ModelRef, Ref } from 'vue';

export const getAppName = () => import.meta.env.VITE_APP_NAME || 'Laravel';
export const DEVELOPER_NAME = 'WentTheFox';
export const GITHUB_REPO_URL = 'https://github.com/WentTheFox/SledgeHammerTime';

export const TERMS_UPDATE_DATE_ISO = "2025-05-11T04:15:14.251Z";
export const PRIVACY_UPDATE_DATE_ISO = "2026-12-17T00:49:12.000Z";

export const inputRangeLimitBlurHandlerFactory = (targetRef: Ref<number> | ModelRef<number>) => (e: FocusEvent): void => {
  const limitedValue = rangeLimitInput(e.target);
  if (limitedValue === targetRef.value)
    return;

  targetRef.value = limitedValue;
};

export const computeCurrentLanguage = (page: PageProps): CurrentLanguageData => {
  const languages = (page.app?.languages ?? { [FALLBACK_LANGUAGE]: FALLBACK_LANGUAGE }) as Record<string, AvailableLanguage>;
  const locale = languages[page.app?.locale ?? FALLBACK_LANGUAGE];
  const languageConfig: LatestLanguageConfigType | undefined = LANGUAGES[locale];
  const supportedLanguages = new Set(page.app?.supportedLanguages ?? [FALLBACK_LANGUAGE]);
  const crowdinProjectId = page.app?.crowdinProjectId;

  return {
    locale,
    languages,
    languageConfig,
    supportedLanguages,
    crowdinProjectId,
  };
};

export const usageDataFetcherFactory = (apiEndpoint: string) => async (options: BotInfoUsageFetchOptions): Promise<BotInfoUsageData[]> => {
  const params = new URLSearchParams();
  params.set('id', options.id);
  params.set('type', options.type);
  const result = await requestJson<BotInfoUsageData[]>(apiEndpoint + '?' + params);
  return result.data;
};

/**
 * Deterministic replacement for Math.random (mulberry32). Server rendered output must equal the client's first render to hydrate cleanly,
 * so anything random that is rendered during SSR needs a fresh generator with a fixed seed created in the component's setup
 * (not at module level, where the state would carry over between SSR requests).
 */
export const createSeededRandom = (seed: number) => {
  let state = seed >>> 0;
  return (): number => {
    state = (state + 0x6D2B79F5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
};

export const randomlyGenerateCommandUsageData = (totalCount: number): BotInfoUsageData[] => {
  const results: BotInfoUsageData[] = [];
  let remainingCount = totalCount;
  const distributeDays = 90;
  const amplifyFactor = totalCount / 500;
  const averageDailyUse = totalCount / distributeDays;
  const now = new Date();
  for (let i = distributeDays; i >= 0; i--) {
    const dailyCount = i === 0 || remainingCount < averageDailyUse
      ? remainingCount
      : Math.round(averageDailyUse + (Math.sin(remainingCount / distributeDays) * amplifyFactor));
    remainingCount -= dailyCount;
    results.push({
      date: format(subDays(now, i), 'yyyy-MM-dd'),
      value: dailyCount,
    });
  }
  return results;
};

/**
 * The bot's usage plus an API source that starts a month in and an MCP source that only picked up in the last weeks
 */
export const randomlyGenerateMixedSourceUsageData = (): BotInfoUsageData[] => {
  const botData = randomlyGenerateCommandUsageData(Math.round(10e3 + Math.random() * 5e3));
  return botData.flatMap(({ date, value }, index) => {
    const rows: BotInfoUsageData[] = [{ date, value, source: 'discord-bot' }];
    if (index > 30) rows.push({ date, value: Math.round(value * Math.random() * 0.3), source: 'api' });
    if (index > 70) rows.push({ date, value: Math.round(value * Math.random() * 0.15), source: 'mcp' });
    return rows;
  });
};
