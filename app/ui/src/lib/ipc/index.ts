import { isTauri } from '@tauri-apps/api/core';
import type { CommandError } from './bindings.ts';

export { commands, events } from './bindings.ts';
export type * from './bindings.ts';

/** False when the UI runs in a plain browser (vite dev, tests); IPC calls are skipped then. */
export const inTauri = isTauri();

/** A command failure; the UI shows it through the `error.<code>` message. */
export class IpcError extends Error {
  readonly code: string;
  readonly params: Partial<Record<string, string>>;

  constructor(error: CommandError) {
    super(error.code);
    this.name = 'IpcError';
    this.code = error.code;
    this.params = error.params;
  }
}

export function unwrap<T>(
  result: { status: 'ok'; data: T } | { status: 'error'; error: CommandError }
): T {
  if (result.status === 'error') throw new IpcError(result.error);
  return result.data;
}
