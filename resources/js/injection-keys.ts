import { DateTimeLibrary } from '@/classes/DateTimeLibrary';
import { HourCycle } from '@/classes/DateTimeLibraryLocale';
import { DateTimeLibraryValue, DateTimeLibraryWeekday } from '@/classes/DateTimeLibraryValue';
import { TimezoneSelection } from '@/model/timezone-selection';
import { PageProps, User } from '@/types';
import { LocaleReportData } from '@/utils/crowdin';
import { AvailableLanguage, LatestLanguageConfigType } from '@/utils/language-settings';
import type { Chrono } from 'chrono-node';
import { ComputedRef, DeepReadonly, InjectionKey, Ref } from 'vue';

export const timestampInject = Symbol('timestamp') as InjectionKey<{
    currentTimestamp: ComputedRef<DateTimeLibraryValue | null>;
    currentTimestampDirect: ComputedRef<DateTimeLibraryValue | null>;
    setNlpDate: (date: Date | null) => void;
    isLocked: ComputedRef<boolean>;
    lockedTimestampUrl: ComputedRef<string>;
    unlockedTimestampUrl: ComputedRef<string>;
    currentDate: Readonly<Ref<string>>;
    currentTime: Readonly<Ref<string>>;
    currentTimezone: Ref<TimezoneSelection>;
    changeDateString: (value: string) => void;
    changeTimeString: (value: string) => void;
    changeDateTimeString: (value: string) => void;
    changeTimezone: (value: TimezoneSelection) => void;
    setCurrentTime: () => void;
    unlock: () => void;
}>;

export const themeInject = Symbol('theme') as InjectionKey<{
    readonly isLightTheme: boolean;
    readonly usingSystemStyle: boolean;
    readonly changeTheme: (isLight: boolean | null) => void;
}>;

export interface LayoutProps {
    languageSelector: boolean;
}

export const defaultLayoutProps: LayoutProps = {
    languageSelector: true,
};

export const layoutOptionsInject = Symbol('layoutOptions') as InjectionKey<LayoutProps>;

export interface LocalSettingsValue {
    readonly naturalLanguageInputEnabled: boolean | null;
    readonly naturalLanguageInputAvailable: boolean;
    readonly customDateInputEnabled: boolean | null;
    readonly customTimeInputEnabled: boolean | null;
    readonly combinedInputsEnabled: boolean | null;
    readonly flatUiEnabled: boolean | null;
    /**
     * This value will not be flipped on RTL layouts
     */
    readonly rawSidebarOnRight: boolean | null;
    readonly sidebarOnRight: boolean | null;
    readonly sidebarOpen: boolean | null;
    readonly isLightTheme: boolean | null;
    readonly hideHowTo: boolean | null;
    /** ISO timestamp of when the site-wide notice was dismissed, compared to the time of the latest update */
    readonly privacyNoticeDismissedAt: string | null;
    readonly hourCycle: HourCycle | null;
    readonly firstDayOfWeek: DateTimeLibraryWeekday | null;
    readonly timezoneStickyHeaders: boolean | null;
    readonly localHiddenFormats: readonly string[];
    readonly localFormatOrder: readonly string[];
    readonly toggleLocalHiddenFormat: (format: string) => void;
    readonly setLocalFormatOrder: (order: string[]) => void;
    readonly toggleNaturalLanguageInput: (e: Event) => void;
    readonly toggleCustomDateInput: (e: Event) => void;
    readonly toggleCustomTimeInput: (e: Event) => void;
    readonly toggleSeparateInputs: (e: Event) => void;
    readonly toggleFlatUi: (e: Event) => void;
    readonly toggleSidebarOnRight: VoidFunction;
    readonly setSidebarOpen: (value: boolean) => void;
    readonly setLightTheme: (isLight: boolean | null) => void;
    readonly setHourCycle: (e: Event) => void;
    readonly setFirstDayOfWeek: (e: Event) => void;
    readonly toggleTimezoneStickyHeaders: (e: Event) => void;
    readonly setHideHowTo: (value: boolean) => void;
    readonly setPrivacyNoticeDismissedAt: (isoTimestamp: string | null) => void;
}

export const localSettingsInject = Symbol('localSettings') as InjectionKey<LocalSettingsValue>;

export const formControlIdInject = Symbol('formControlId') as InjectionKey<ComputedRef<string | undefined>>;
export const formControlDisabledInject = Symbol('formControlDisabled') as InjectionKey<
    ComputedRef<boolean | undefined>
>;
export const formControlFullWidthInject = Symbol('formControlFullWidth') as InjectionKey<
    ComputedRef<boolean | undefined>
>;

export const positionAnchor = Symbol('positionAnchor') as InjectionKey<`--${string}`>;

export const pagePropsInject = Symbol('pagePropsInject') as InjectionKey<Ref<PageProps>>;

export const userInfoInject = Symbol('userInfoInject') as InjectionKey<Ref<User | null>>;
export const userInfoLoadingInject = Symbol('userInfoLoadingInject') as InjectionKey<Ref<boolean>>;
export const crowdinDataInject = Symbol('crowdinDataInject') as InjectionKey<Ref<LocaleReportData | null>>;
export const crowdinDataLoadingInject = Symbol('crowdinDataLoadingInject') as InjectionKey<Ref<boolean>>;

export interface CurrentLanguageData {
    locale: AvailableLanguage;
    languages: Record<string, AvailableLanguage>;
    languageConfig: LatestLanguageConfigType | undefined;
    supportedLanguages: Set<string>;
    crowdinProjectId?: string;
}

export const currentLanguageInject = Symbol('currentLanguageInject') as InjectionKey<Ref<CurrentLanguageData>>;

export const devModeInject = Symbol('devModeInject') as InjectionKey<Ref<boolean>>;

export type ScrollToSectionFunction = (id: string | undefined) => void;

export const scrollToAnchorInject = Symbol('scrollToSectionInject') as InjectionKey<ScrollToSectionFunction>;

export const dateTimeLibraryInject = Symbol('dateTimeLibraryInject') as InjectionKey<
    DeepReadonly<ComputedRef<DateTimeLibrary>>
>;

export const timeSyncInject = Symbol('timeSyncInject') as InjectionKey<
    DeepReadonly<{
        t0: DateTimeLibraryValue | null;
        t1: DateTimeLibraryValue | null;
        t2: DateTimeLibraryValue | null;
        t3: DateTimeLibraryValue | null;
        ntpOffsetMs: number;
        syncing: boolean;
        syncTime(): Promise<void>;
    }>
>;

export interface BotInfoUsageFetchOptions {
    id: string;
    type: 'command' | 'option';
}

export interface BotInfoUsageData {
    date: string;
    value: number;
    /**
     * Where the usage came from, the bot when missing (what was recorded before there were sources, and the design page's data)
     */
    source?: string;
}

export type UsageDataFetchFunction = (options: BotInfoUsageFetchOptions) => Promise<BotInfoUsageData[]>;

export const usageDataFetcherInject = Symbol('usageDataFetcherInject') as InjectionKey<UsageDataFetchFunction>;

export const isJsUnavailableInject = Symbol('isJsUnavailableInject') as InjectionKey<DeepReadonly<Ref<boolean>>>;

export const chronoInject = Symbol('chronoInject') as InjectionKey<ComputedRef<Chrono | null>>;

export enum InputMethod {
    KEYBOARD = 'keyboard',
    MOUSE = 'mouse',
    TOUCH = 'touch',
    UNKNOWN = 'unknown',
}

export const inputMethodInject = Symbol('inputMethodInject') as InjectionKey<DeepReadonly<Ref<InputMethod>>>;

export const avatarUrlMapInject = Symbol('avatarUrlMapInject') as InjectionKey<ComputedRef<Record<string, string>>>;
