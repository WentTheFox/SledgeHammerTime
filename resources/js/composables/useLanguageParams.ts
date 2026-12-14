import { clientHydrated } from '@/composables/useClientHydrated';
import { usePage } from '@inertiajs/vue3';
import { useTranslation } from '@went.tf/laravel-rust-i18n/inertia/vue';

/** The picker's query parameters, which links to other pages carry along so the chosen timestamp and time zone survive a visit */
const CARRIED_QUERY_PARAMETERS = ['t', 'tz'] as const;

/**
 * Taken from the browser's URL, and only once the client has taken over: the server render is cached and shared between visitors, so
 * it must not depend on the URL's query
 */
const carriedQuery = (): Record<string, string> => {
    if (!clientHydrated.value) {
        return {};
    }

    const query = new URLSearchParams(window.location.search);

    return Object.fromEntries(
        CARRIED_QUERY_PARAMETERS.flatMap((name) => {
            const value = query.get(name);

            return value ? [[name, value]] : [];
        }),
    );
};

/** The `language` route parameter of the current language, which is empty when the URL has none for it, plus the carried query */
export const useLanguageParams = () => {
    const page = usePage();
    const { tag } = useTranslation();

    return () => {
        const segment = page.props.languageRoutes?.[tag()];

        return { ...(segment ? { language: segment } : {}), ...carriedQuery() };
    };
};
