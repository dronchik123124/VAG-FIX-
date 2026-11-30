import type { Locale } from '#lib/ipc/index.ts';

/** First start without a stored choice: `uk*` gives Ukrainian, anything else English. */
export function localeFromTag(tag: string | undefined): Locale {
  return tag?.toLowerCase().split(/[-_.]/)[0] === 'uk' ? 'uk' : 'en';
}
