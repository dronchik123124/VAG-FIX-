import { describe, expect, it } from 'vitest';
import { localeFromTag } from '#lib/locale.ts';
import { m } from '#lib/paraglide/messages.js';

describe('Ukrainian plurals', () => {
  const cases: [number, string][] = [
    [1, '1 накопичувач'],
    [2, '2 накопичувачі'],
    [5, '5 накопичувачів'],
    [11, '11 накопичувачів'],
    [21, '21 накопичувач'],
    [22, '22 накопичувачі'],
    [25, '25 накопичувачів']
  ];
  for (const [count, expected] of cases) {
    it(String(count), () => {
      expect(m.example_drive_count({ count }, { locale: 'uk' })).toBe(expected);
    });
  }

  it('uses one/other in English', () => {
    expect(m.example_drive_count({ count: 1 }, { locale: 'en' })).toBe('1 drive');
    expect(m.example_drive_count({ count: 21 }, { locale: 'en' })).toBe('21 drives');
  });
});

describe('first-start locale', () => {
  it('picks Ukrainian only for uk tags', () => {
    expect(localeFromTag('uk')).toBe('uk');
    expect(localeFromTag('uk-UA')).toBe('uk');
    expect(localeFromTag('en-US')).toBe('en');
    expect(localeFromTag('ru-UA')).toBe('en');
    expect(localeFromTag(undefined)).toBe('en');
  });
});
