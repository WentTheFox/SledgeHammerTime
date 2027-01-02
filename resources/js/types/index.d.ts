import type { LocaleReportData } from '@/utils/crowdin';

export interface User {
    id: string;
    name: string;
    hiddenFormats?: string[] | null;
    horizonAccess?: boolean;
}

export type PageProps<T extends Record<string, unknown> = Record<string, unknown>> = T & {
    name?: string;
    /** The locale the server resolved, e.g. `en` or `pt_BR` */
    locale?: string;
    /** The locale as a BCP 47 language tag, e.g. `pt-BR` */
    languageTag?: string;
    /** The home page in the current language, e.g. `/pt-BR` */
    homeUrl?: string;
    /** The application's URL without a trailing slash, e.g. `https://hammertime.cyou` */
    appUrl?: string;
    /** The URL segment of every language, keyed by its language tag, e.g. `zh-CN` is served under `zh` */
    languageRoutes?: Record<string, string>;
    /** Who translated the current language and how far along it is */
    crowdinData?: LocaleReportData | null;
    developerUrl?: string;
    /** The invite to the Discord server, when one is configured */
    discordInviteUrl?: string | null;
    /** The trace of the request that rendered the page, to quote in bug reports */
    traceId?: string | null;
    developerAvatarUrl?: string;
    developerCredit?: { name: string | null; url: string; avatarUrl: string };
    contributors?: import('@/Components/GithubUserInfo.vue').GithubUserInfoProps[];
    app?: {
        crowdinProjectId: string;
        statusPageUrl: string | null;
        readOnly: boolean;
        /** The theme the visitor chose, or null to follow the system */
        theme: 'light' | 'dark' | null;
    };
    auth?: {
        user: User | null;
    };
};
