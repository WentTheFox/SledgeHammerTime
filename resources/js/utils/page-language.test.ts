import type { HttpClient, HttpRequestConfig } from '@inertiajs/core';
import { describe, expect, it, vi } from 'vitest';
import { withPageLanguage } from './page-language';

const send = async (method: HttpRequestConfig['method'], tag: string | undefined) => {
    const request = vi.fn<HttpClient['request']>().mockResolvedValue({ status: 200, data: '', headers: {} });
    await withPageLanguage({ request }, () => tag).request({
        method,
        url: '/profile',
        headers: { 'X-Inertia': 'true' },
    });

    return request.mock.calls[0]?.[0].headers;
};

describe('withPageLanguage', () => {
    it.each(['post', 'put', 'patch', 'delete'] as const)('sends the language of the page with a %s', async (method) => {
        expect(await send(method, 'de')).toEqual({ 'X-Inertia': 'true', 'Accept-Language': 'de' });
    });

    it('leaves a get to the URL and the browser', async () => {
        expect(await send('get', 'de')).toEqual({ 'X-Inertia': 'true' });
    });

    it('adds nothing when the page has no language', async () => {
        expect(await send('patch', undefined)).toEqual({ 'X-Inertia': 'true' });
    });
});
