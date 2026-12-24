import { afterEach, describe, expect, it, vi } from 'vitest';
import { HttpError, requestJson, setRequestFailureListener } from './http';

const stubFetch = (response: Response | Error) => {
  const fetchMock = vi.fn(async () => {
    if (response instanceof Error) throw response;
    return response;
  });
  vi.stubGlobal('fetch', fetchMock);
  return fetchMock;
};

afterEach(() => {
  vi.unstubAllGlobals();
  setRequestFailureListener(() => {});
});

describe('requestJson', () => {
  it('sends a JSON body with the CSRF token from the cookie', async () => {
    vi.stubGlobal('document', { cookie: 'a=1; XSRF-TOKEN=abc%3D' });
    const fetchMock = stubFetch(new Response('{"ok":true}'));

    const { data } = await requestJson('/settings', { method: 'POST', body: { a: 'b' } });

    expect(data).toEqual({ ok: true });
    expect(fetchMock).toHaveBeenCalledWith('/settings', {
      method: 'POST',
      body: '{"a":"b"}',
      headers: {
        'Accept': 'application/json, text/plain, */*',
        'Content-Type': 'application/json',
        'X-Requested-With': 'XMLHttpRequest',
        'X-XSRF-TOKEN': 'abc=',
      },
    });
  });

  it('throws and reports a non-2xx response', async () => {
    const listener = vi.fn();
    setRequestFailureListener(listener);
    stubFetch(new Response('busy', { status: 503, headers: { 'X-Trace-Id': 'abc' } }));

    const error = await requestJson('/x').catch((e: unknown) => e) as HttpError;

    expect(error).toBeInstanceOf(HttpError);
    expect(error.status).toBe(503);
    expect(error.response?.data).toBe('busy');
    expect(error.response?.headers.get('x-trace-id')).toBe('abc');
    expect(listener).toHaveBeenCalledWith(error);
  });

  it('wraps a network failure', async () => {
    stubFetch(new TypeError('fetch failed'));

    const error = await requestJson('/x').catch((e: unknown) => e) as HttpError;

    expect(error).toBeInstanceOf(HttpError);
    expect(error.status).toBeUndefined();
  });
});
