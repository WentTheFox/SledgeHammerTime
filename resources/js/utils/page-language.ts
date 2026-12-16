import type { HttpClient } from '@inertiajs/core';

/**
 * Forms post to URLs without a language in them, so they say which language their page is in: what the server answers with,
 * such as validation errors, has to match the page and not the browser.
 */
export const withPageLanguage = (client: HttpClient, languageTag: () => string | undefined): HttpClient => ({
    request(config) {
        const tag = languageTag();
        if (!tag || config.method === 'get') {
            return client.request(config);
        }

        return client.request({ ...config, headers: { ...config.headers, 'Accept-Language': tag } });
    },
});
