import { describe, expect, it } from 'vitest';
import { ARM_DELAY_MS, ARM_TIMEOUT_MS, ArmedConfirm, validLabel } from './confirm.ts';

describe('ArmedConfirm', () => {
  function clock() {
    let t = 1000;
    return { now: () => t, advance: (ms: number) => (t += ms) };
  }

  it('needs two deliberate activations', () => {
    const c = clock();
    const confirm = new ArmedConfirm(c.now);
    expect(confirm.activate()).toBe(false);
    expect(confirm.armed).toBe(true);
    c.advance(ARM_DELAY_MS);
    expect(confirm.activate()).toBe(true);
    expect(confirm.armed).toBe(false);
  });

  it('ignores a key repeat or double click', () => {
    const c = clock();
    const confirm = new ArmedConfirm(c.now);
    confirm.activate();
    c.advance(30);
    expect(confirm.activate()).toBe(false);
    c.advance(30);
    expect(confirm.activate()).toBe(false);
  });

  it('disarms after a while', () => {
    const c = clock();
    const confirm = new ArmedConfirm(c.now);
    confirm.activate();
    c.advance(ARM_TIMEOUT_MS);
    expect(confirm.armed).toBe(false);
    expect(confirm.activate()).toBe(false);
    expect(confirm.armed).toBe(true);
  });
});

describe('validLabel', () => {
  it('follows the FAT label rules', () => {
    expect(validLabel('VAGFLASH_FW')).toBe(true);
    expect(validLabel('VAGFLASH_FW1')).toBe(false);
    expect(validLabel('lower')).toBe(false);
    expect(validLabel('')).toBe(false);
    expect(validLabel(' A')).toBe(false);
    expect(validLabel('A.B')).toBe(false);
  });
});
