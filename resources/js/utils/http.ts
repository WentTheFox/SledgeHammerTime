/**
 * A small wrapper around the native fetch for JSON requests. It has no framework imports, so the scripts in utils/ can use
 * it too.
 */

export interface HttpResult<T> {
  data: T;
  status: number;
  headers: Headers;
}

/** A request that got a non-2xx response, or none at all (status is undefined in that case) */
export class HttpError extends Error {
  constructor(
    readonly url: string,
    readonly response?: HttpResult<unknown>,
    options?: ErrorOptions,
  ) {
    super(response ? `Request failed with status code ${response.status}` : 'Network error', options);
    this.name = 'HttpError';
  }

  get status(): number | undefined {
    return this.response?.status;
  }
}

export interface RequestOptions {
  method?: 'GET' | 'POST';
  /** Sent as JSON */
  body?: unknown;
  headers?: Record<string, string>;
}

let failureListener: ((error: HttpError) => void) | undefined;

/** Called for every request that fails, before the error is thrown to the caller */
export const setRequestFailureListener = (listener: (error: HttpError) => void): void => {
  failureListener = listener;
};

// Laravel checks the CSRF token of a write against the XSRF-TOKEN cookie it set
const readXsrfToken = (): string | null => {
  if (typeof document === 'undefined') return null;
  const match = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]*)/);
  return match ? decodeURIComponent(match[1]) : null;
};

const parseBody = (text: string): unknown => {
  try {
    return JSON.parse(text);
  } catch {
    return text;
  }
};

export const requestJson = async <T>(url: string, { method = 'GET', body, headers }: RequestOptions = {}): Promise<HttpResult<T>> => {
  const requestHeaders: Record<string, string> = {
    'Accept': 'application/json, text/plain, */*',
    'X-Requested-With': 'XMLHttpRequest',
    ...headers,
  };
  if (body !== undefined) {
    requestHeaders['Content-Type'] = 'application/json';
  }
  const xsrfToken = method === 'GET' ? null : readXsrfToken();
  if (xsrfToken !== null) {
    requestHeaders['X-XSRF-TOKEN'] = xsrfToken;
  }

  const fail = (error: HttpError): never => {
    failureListener?.(error);
    throw error;
  };

  let response: Response;
  let text: string;
  try {
    response = await fetch(url, {
      method,
      headers: requestHeaders,
      body: body === undefined ? undefined : JSON.stringify(body),
    });
    text = await response.text();
  } catch (cause) {
    return fail(new HttpError(url, undefined, { cause }));
  }

  const result = { data: parseBody(text) as T, status: response.status, headers: response.headers };

  return response.ok ? result : fail(new HttpError(url, result));
};
