import { describe, expect, it } from 'vitest';
import { countActiveApiKeys, isApiKeyExpired } from './api-keys';

const now = Date.parse('2026-12-13T18:00:00.000Z');

describe('isApiKeyExpired', () => {
  it('never expires a key without an expiry', () => {
    expect(isApiKeyExpired({ expiresAt: null }, now)).toBe(false);
  });

  it('expires a key once its expiry has passed', () => {
    expect(isApiKeyExpired({ expiresAt: '2026-12-13T17:59:59.000Z' }, now)).toBe(true);
    expect(isApiKeyExpired({ expiresAt: '2026-12-13T18:00:00.000Z' }, now)).toBe(true);
  });

  it('keeps a key with an expiry in the future', () => {
    expect(isApiKeyExpired({ expiresAt: '2026-12-13T18:00:01.000Z' }, now)).toBe(false);
  });
});

describe('countActiveApiKeys', () => {
  it('leaves expired keys out of the count', () => {
    expect(countActiveApiKeys([
      { expiresAt: null },
      { expiresAt: '2027-01-01T00:00:00.000Z' },
      { expiresAt: '2026-12-01T00:00:00.000Z' },
    ], now)).toBe(2);
  });

  it('counts nothing for no keys', () => {
    expect(countActiveApiKeys([], now)).toBe(0);
  });
});
