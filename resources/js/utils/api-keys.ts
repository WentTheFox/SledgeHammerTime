/**
 * Whether an API key no longer works because its expiry has passed. Keys without an expiry never expire.
 */
export const isApiKeyExpired = (key: { expiresAt: string | null }, now: number = Date.now()): boolean =>
  key.expiresAt !== null && new Date(key.expiresAt).getTime() <= now;

/**
 * The keys that take up a slot of the per-user limit: expired ones are still listed (so they can be rotated) until the
 * server prunes them, but they do not count, the same as in ApiKeyService::countActiveFor()
 */
export const countActiveApiKeys = (keys: ReadonlyArray<{ expiresAt: string | null }>, now: number = Date.now()): number =>
  keys.filter((key) => !isApiKeyExpired(key, now)).length;
