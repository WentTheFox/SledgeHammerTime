import { usePage } from '@inertiajs/vue3';
import { useTranslation } from '@went.tf/laravel-rust-i18n/inertia/vue';

/** The `language` route parameter of the current language, which is empty when the URL has none for it */
export const useLanguageParams = () => {
    const page = usePage();
    const { tag } = useTranslation();

    return () => {
        const segment = page.props.languageRoutes?.[tag()];

        return segment ? { language: segment } : {};
    };
};
