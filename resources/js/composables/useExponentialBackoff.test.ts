import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { useExponentialBackoff } from './useExponentialBackoff';

vi.mock('vue', async (importOriginal) => ({
  ...await importOriginal<typeof import('vue')>(),
  inject: () => undefined,
}));

beforeEach(() => {
  vi.useFakeTimers();
  vi.spyOn(console, 'info').mockImplementation(() => {});
  vi.spyOn(console, 'warn').mockImplementation(() => {});
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

describe('useExponentialBackoff', () => {
  it('schedules nothing without a window (server-side rendering)', async () => {
    vi.stubGlobal('window', undefined);
    const execute = vi.fn(() => true);

    useExponentialBackoff('test', execute).start();

    expect(vi.getTimerCount()).toBe(0);
    await vi.runAllTimersAsync();
    expect(execute).not.toHaveBeenCalled();
  });

  it('retries after a rejected execution', async () => {
    vi.stubGlobal('window', {});
    const execute = vi.fn()
      .mockRejectedValueOnce(new TypeError('fetch failed'))
      .mockResolvedValue(true);

    useExponentialBackoff('test', execute).start();

    await vi.advanceTimersByTimeAsync(500);
    expect(execute).toHaveBeenCalledTimes(1);
    await vi.advanceTimersByTimeAsync(1000);
    expect(execute).toHaveBeenCalledTimes(2);
    expect(vi.getTimerCount()).toBe(0);
  });
});
