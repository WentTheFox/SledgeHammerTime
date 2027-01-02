/**
 * Whether an API key no longer works because its expiry has passed. Keys without an expiry never expire.
 */
export const isApiKeyExpired = (key: { expiresAt: string | null }, now: number = Date.now()): boolean =>
    key.expiresAt !== null && new Date(key.expiresAt).getTime() <= now;
