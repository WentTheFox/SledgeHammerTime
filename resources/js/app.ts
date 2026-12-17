import '@fontsource-variable/montserrat/wght.css';
// Part of the page's CSS so that server-rendered icons are sized before the app boots; first, so ours can override it
import '@fortawesome/fontawesome-svg-core/styles.css';
import '../css/app.css';
import '../css/app.scss';
import 'tippy.js/dist/tippy.css';
import { i18nPlugin } from '@went.tf/laravel-rust-i18n/inertia/vue';
import { markClientHydrated } from '@/composables/useClientHydrated';
import { getDateFnsNormalizedLocaleName, preloadDateFnsLocale } from '@/classes/DateFnsDTL';
import { withPageLanguage } from '@/utils/page-language';
import { withReadOnlyRetry } from '@/utils/read-only-retry';
import { withRequestFailedToast } from '@/utils/request-failed-toast';
import { renewTraceOptOut } from '@/utils/trace-opt-out';
import { config as fontAwesomeConfig } from '@fortawesome/fontawesome-svg-core';
import { xhrHttpClient } from '@inertiajs/core';
import { createInertiaApp, router, usePage } from '@inertiajs/vue3';
import { resolvePageComponent } from 'laravel-vite-plugin/inertia-helpers';
import type { DefineComponent } from 'vue';

fontAwesomeConfig.autoAddCss = false;

void createInertiaApp({
    serverHead: true,
    // Writes rejected while a deploy has the site read-only (503 + Retry-After) are sent again once it is over
    http: withPageLanguage(withRequestFailedToast(withReadOnlyRetry(xhrHttpClient)), () => usePage().props.languageTag),
    progress: {
        color: '#5865F2',
    },
    // The date library formats with the page's locale, which has to be loaded before anything renders
    resolve: async (name, page) => {
        await preloadDateFnsLocale(getDateFnsNormalizedLocaleName(String(page?.props.locale ?? 'en')));

        return resolvePageComponent(`./pages/${name}.vue`, import.meta.glob<DefineComponent>('./pages/**/*.vue'));
    },
    withApp: (app) => app.use(i18nPlugin),
}).then(() => {
    // Lets the post-deploy smoke test (tests/smoke) know the client app is interactive; Vue sets no marker when it hydrates
    document.getElementById('app')?.setAttribute('data-mounted', 'true');
    markClientHydrated();
    renewTraceOptOut();
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
