import { getDateFnsNormalizedLocaleName, preloadDateFnsLocale } from '@/classes/DateFnsDTL';
import { PageProps } from '@/types';
import { createInertiaApp } from '@inertiajs/vue3';
import createServer from '@inertiajs/vue3/server';
import { renderToString } from '@vue/server-renderer';
import { resolvePageComponent } from 'laravel-vite-plugin/inertia-helpers';
import { fallbackPlurals } from '@/utils/fallback-plurals';
import { i18nVue } from 'laravel-vue-i18n';
import { createSSRApp, DefineComponent, h } from 'vue';
import { ZiggyVue } from 'ziggy-js';

const fallbackAppName = 'HammerTime';
createServer(
  async (page) => {
    const typedProps = page.props as unknown as PageProps;
    const pageAppProps = typedProps.app;
    const pageBcp47Locale = pageAppProps?.languages?.[pageAppProps?.locale ?? ''];
    await preloadDateFnsLocale(getDateFnsNormalizedLocaleName(pageBcp47Locale ?? 'en'));
    return createInertiaApp({
      page,
      render: renderToString,
      title: (title) => {
        const appName = typedProps.app?.name ?? fallbackAppName;
        return title ? `${title} - ${appName}` : appName;
      },
      resolve: (name) => resolvePageComponent(`./Pages/${name}.vue`, import.meta.glob<DefineComponent>('./Pages/**/*.vue')),
      setup({ App, props, plugin }) {
        return createSSRApp({ render: () => h(App, props) })
          .use(plugin)
          .use(ZiggyVue, typedProps.ziggy)
          .use(i18nVue, {
            lang: (props.initialPage.props as unknown as PageProps).app?.locale ?? 'en',
            fallbackLang: 'en',
            fallbackMissingTranslations: true,
            resolve: (lang: string) => {
              const langJsonImporters = import.meta.glob(`../../lang/php_*.json`, { eager: true });
              const result = langJsonImporters[`../../lang/php_${lang}.json`];
              if (typeof result !== 'object' || result === null || !('default' in result)) {
                throw new Error(`Missing default export in json for lang ${lang}`);
              }
              return result.default as Record<string, string>;
            },
          })
          .use(fallbackPlurals);
      },
    });
  },
  {
    cluster: import.meta.env.VITE_INERTIA_CLUSTER === 'true',
    // Defaults to the package's own default (13714) when unset, matching
    // production. Lets a second worktree of this same app on the same
    // host (e.g. a beta/staging copy) run its own SSR server without
    // colliding on the port — see VITE_INERTIA_SSR_PORT in that
    // worktree's .env. Laravel's own INERTIA_SSR_URL config controls
    // only where Laravel calls OUT to render, not what port this
    // process itself binds — the two must be kept in sync by hand.
    ...(import.meta.env.VITE_INERTIA_SSR_PORT ? { port: Number(import.meta.env.VITE_INERTIA_SSR_PORT) } : {}),
    // Loopback unless VITE_INERTIA_SSR_HOST says otherwise. The package's own default is 0.0.0.0, which put
    // the render endpoint on the public interface, while Laravel only ever calls it on 127.0.0.1
    // (INERTIA_SSR_URL). Like the port, this is read when the bundle is built.
    host: import.meta.env.VITE_INERTIA_SSR_HOST || '127.0.0.1',
  },
);
