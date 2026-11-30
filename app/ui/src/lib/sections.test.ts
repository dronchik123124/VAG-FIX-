import { describe, expect, it } from 'vitest';
import { sections, shortcutSection } from './sections.ts';

const key = (init: KeyboardEventInit) => init as KeyboardEvent;

describe('section shortcuts', () => {
  it('maps Cmd+1..7 on macOS and Ctrl+1..7 elsewhere', () => {
    expect(shortcutSection(key({ key: '1', metaKey: true }), true)).toBe(0);
    expect(shortcutSection(key({ key: '7', ctrlKey: true }), false)).toBe(6);
    expect(sections[6].route).toBe('/(app)/settings');
  });

  it('ignores other modifiers and keys', () => {
    expect(shortcutSection(key({ key: '1', ctrlKey: true }), true)).toBeUndefined();
    expect(shortcutSection(key({ key: '1', metaKey: true }), false)).toBeUndefined();
    expect(shortcutSection(key({ key: '8', ctrlKey: true }), false)).toBeUndefined();
    expect(shortcutSection(key({ key: '0', ctrlKey: true }), false)).toBeUndefined();
    expect(
      shortcutSection(key({ key: '2', ctrlKey: true, shiftKey: true }), false)
    ).toBeUndefined();
    expect(shortcutSection(key({ key: '2' }), false)).toBeUndefined();
  });
});
