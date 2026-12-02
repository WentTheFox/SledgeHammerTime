import type { BotInfoUsageData, BotInfoUsageFetchOptions } from '@/injection-keys';
import { rangeLimitInput } from '@/utils/time';
import { ModelRef, Ref } from 'vue';

export const inputRangeLimitBlurHandlerFactory =
    (targetRef: Ref<number> | ModelRef<number>) =>
    (e: FocusEvent): void => {
        const limitedValue = rangeLimitInput(e.target);
        if (limitedValue === targetRef.value) return;

        targetRef.value = limitedValue;
    };

export const DEVELOPER_NAME = 'WentTheFox';
export const GITHUB_REPO_URL = 'https://github.com/WentTheFox/SledgeHammerTime';

export const TERMS_UPDATE_DATE_ISO = '2025-05-11T04:15:14.251Z';
export const PRIVACY_UPDATE_DATE_ISO = '2026-11-13T00:31:57.000Z';

export const usageDataFetcherFactory =
    (apiEndpoint: string) =>
    async (options: BotInfoUsageFetchOptions): Promise<BotInfoUsageData[]> => {
        const params = new URLSearchParams({ id: options.id, type: options.type });
        const response = await fetch(`${apiEndpoint}?${params}`, { headers: { accept: 'application/json' } });

        return (await response.json()) as BotInfoUsageData[];
    };
