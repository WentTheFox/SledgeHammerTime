import {
  decodeTimezoneMap,
  formatOffsetMinutes,
  getCanonicalZoneName,
  getZoneOffsetMinutes,
  TimezoneMapData,
} from '@/utils/timezone-map';
import { describe, expect, it } from 'vitest';

// Two squares sharing their middle edge (arc 1), drawn in a 10 by 10 space with the y axis flipped
const data: TimezoneMapData = {
  source: 'test',
  width: 10,
  height: 10,
  transform: { scale: [1, -1], translate: [0, 10] },
  arcs: [
    // Left square without its right edge: (5,0) -> (0,0) -> (0,10) -> (5,10)
    [[5, 0], [-5, 0], [0, 10], [5, 0]],
    // Shared edge: (5,10) -> (5,0)
    [[5, 10], [0, -10]],
    // Right square without its left edge, stored backwards: (5,10) -> (10,10) -> (10,0) -> (5,0)
    [[5, 10], [5, 0], [0, -10], [-5, 0]],
  ],
  zones: [
    ['Test/Left', 0, [[0, 1]]],
    ['Test/Right', 1, [[[~2, 1]]]],
  ],
};

describe('decodeTimezoneMap', () => {
  it('should build closed SVG paths with the y axis flipped', () => {
    const [left] = decodeTimezoneMap(data);
    expect(left).toEqual({ tzid: 'Test/Left', path: 'M5 10L0 10L0 0L5 0L5 10Z' });
  });

  it('should reverse arcs referenced with a negative index and support MultiPolygons', () => {
    const [, right] = decodeTimezoneMap(data);
    expect(right).toEqual({ tzid: 'Test/Right', path: 'M5 10L10 10L10 0L5 0L5 10Z' });
  });
});

describe('getCanonicalZoneName', () => {
  it('should resolve a valid zone name', () => {
    expect(getCanonicalZoneName('Europe/Budapest')).toBe('Europe/Budapest');
  });

  it('should return null for an unknown zone name', () => {
    expect(getCanonicalZoneName('Not/AZone')).toBeNull();
  });
});

describe('getZoneOffsetMinutes', () => {
  it('should return the offset including DST', () => {
    expect(getZoneOffsetMinutes('Asia/Kolkata', new Date('2026-01-01T00:00:00Z'))).toBe(330);
    expect(getZoneOffsetMinutes('America/Chicago', new Date('2026-01-01T00:00:00Z'))).toBe(-360);
    expect(getZoneOffsetMinutes('America/Chicago', new Date('2026-07-01T00:00:00Z'))).toBe(-300);
    expect(getZoneOffsetMinutes('Etc/UTC', new Date('2026-07-01T00:00:00Z'))).toBe(0);
  });
});

describe('formatOffsetMinutes', () => {
  it('should format positive, negative and zero offsets', () => {
    expect(formatOffsetMinutes(330)).toBe('GMT+05:30');
    expect(formatOffsetMinutes(-210)).toBe('GMT-03:30');
    expect(formatOffsetMinutes(0)).toBe('GMT+00:00');
  });
});
