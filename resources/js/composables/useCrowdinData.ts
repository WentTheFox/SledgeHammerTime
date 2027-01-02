import { crowdinDataInject } from '@/injection-keys';
import { route } from '@/utils/route';
import type { LocaleReportData } from '@/utils/crowdin';
import { useLanguageParams } from '@/composables/useLanguageParams';
import { usePage } from '@inertiajs/vue3';
import { inject, onMounted, provide, ref, watch } from 'vue';

/**
 * Provides the translation progress and credits. A cached page carries the numbers from when it was cached, so they are
 * replaced with the current ones once the page is in the browser.
 */
export const provideCrowdinData = () => {
    const page = usePage();
    const languageParams = useLanguageParams();
    const crowdinData = ref<LocaleReportData | null>(page.props.crowdinData ?? null);

    watch(
        () => page.props.crowdinData,
        (data) => {
            crowdinData.value = data ?? null;
        },
    );

    onMounted(async () => {
        const { language } = languageParams();
        if (!language) return;

        try {
            const response = await fetch(route('translation_progress.show', { language }), {
                headers: { accept: 'application/json' },
            });
            if (response.ok) {
                crowdinData.value = (await response.json()) as LocaleReportData;
            }
        } catch (error) {
            // The numbers in the page are good enough when the refresh fails
            console.warn('Could not refresh the translation progress', error);
        }
    });

    provide(crowdinDataInject, crowdinData);

    return crowdinData;
};

export const useCrowdinData = () => {
    const page = usePage();

    return inject(crowdinDataInject, () => ref(page.props.crowdinData ?? null), true);
};
