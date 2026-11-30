import { inTauri } from '#lib/ipc/index.ts';
import { openUrl } from '@tauri-apps/plugin-opener';

/** Opens a web page in the system browser, never inside the app window. */
export async function openExternal(url: string): Promise<void> {
  if (inTauri) {
    await openUrl(url);
  } else {
    window.open(url, '_blank', 'noopener,noreferrer');
  }
}

/** Second opinions on a train; the train is URL-encoded because it can contain `+`. */
export function mibHelperUrl(train: string): string {
  return `https://mib-helper.com/index.php?train=${encodeURIComponent(train)}`;
}

export function mibVaultUrl(train: string): string {
  return `https://mibvault.com/firmware/${encodeURIComponent(train)}`;
}
