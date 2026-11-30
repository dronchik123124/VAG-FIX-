import type { Brand, Supplier } from '#lib/ipc/index.ts';
import { m } from '#lib/paraglide/messages.js';
import type { Family } from '#lib/catalog.svelte.ts';
import type { Locale } from '#lib/ipc/index.ts';

type MessageFn = () => string;
const messages = m as unknown as Record<string, MessageFn | undefined>;

export function brandLabel(brand: Brand): string {
  return messages[`brand.${brand}`]?.() ?? brand;
}

export function supplierLabel(supplier: string): string {
  return messages[`supplier.${supplier as Supplier}`]?.() ?? supplier;
}

/** Region meaning from the MIB wiki, or undefined for codes it does not list. */
export function regionMeaning(region: string): string | undefined {
  return messages[`region.${region.toLowerCase()}`]?.();
}

export function familyName(family: Family | undefined, id: string, locale: Locale): string {
  return family?.name[locale] ?? id;
}
