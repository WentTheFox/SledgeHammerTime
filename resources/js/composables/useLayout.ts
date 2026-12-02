import { useChrono } from '@/composables/useChrono';
import { provideCrowdinData } from '@/composables/useCrowdinData';
import { useDateTimeLibrary } from '@/composables/useDateTimeLibrary';
import { useInputMethod } from '@/composables/useInputMethod';
import { useLocalSettings } from '@/composables/useLocalSettings';
import { useTheme } from '@/composables/useTheme';
import {
    chronoInject,
    devModeInject,
    CurrentLanguageData,
    currentLanguageInject,
    dateTimeLibraryInject,
    inputMethodInject,
    isJsUnavailableInject,
    layoutOptionsInject,
    LayoutProps,
    localSettingsInject,
    themeInject,
    timeSyncInject,
} from '@/injection-keys';
import { AvailableLanguage, LANGUAGES } from '@/utils/language-settings';
import { useTranslation } from '@went.tf/laravel-rust-i18n/inertia/vue';
import { computed, onMounted, provide, readonly, ref, watch } from 'vue';

/** Provides what the picker's components inject: the page props, the language, the settings and the date library */
export const useLayout = (layoutProps: LayoutProps) => {
    provide(layoutOptionsInject, layoutProps);

    const { tag } = useTranslation();
    const currentLanguage = computed<CurrentLanguageData>(() => ({
        locale: tag() as AvailableLanguage,
        languages: { [tag()]: tag() as AvailableLanguage },
        languageConfig: LANGUAGES[tag() as AvailableLanguage],
        supportedLanguages: new Set(Object.keys(LANGUAGES)),
    }));
    provide(currentLanguageInject, currentLanguage);
    provideCrowdinData();

    const chrono = useChrono(currentLanguage);
    const localSettings = useLocalSettings(currentLanguage, chrono);
    const localSettingsValue = readonly(localSettings);
    provide(localSettingsInject, localSettingsValue);
    provide(themeInject, readonly(useTheme(localSettingsValue)));
    provide(inputMethodInject, readonly(useInputMethod()));
    provide(chronoInject, chrono);

    const isJsUnavailable = ref(true);
    provide(isJsUnavailableInject, readonly(isJsUnavailable));
    onMounted(() => {
        isJsUnavailable.value = import.meta.env.SSR;

        // The page renders without transitions until it has settled
        setTimeout(() => {
            document.body.classList.remove('no-anim');
        }, 1e3);
    });

    watch(
        () => localSettingsValue.flatUiEnabled,
        (isFlatUiEnabled) => {
            if (import.meta.env.SSR) return;

            document.body.classList.toggle('flat-ui', Boolean(isFlatUiEnabled));
        },
        { immediate: true },
    );

    // The picker components only use this to show developer details
    provide(devModeInject, ref(false));

    watch(
        currentLanguage,
        ({ locale, languageConfig }) => {
            if (import.meta.env.SSR) return;

            document.documentElement.lang = locale;
            document.documentElement.dir = languageConfig?.rtl ? 'rtl' : 'ltr';
        },
        { immediate: true },
    );

    const { dateTimeLibrary, timeSync } = useDateTimeLibrary();
    provide(dateTimeLibraryInject, dateTimeLibrary);
    provide(timeSyncInject, readonly(timeSync));
};
