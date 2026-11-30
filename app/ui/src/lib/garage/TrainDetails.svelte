<script lang="ts">
  import { catalog } from '#lib/catalog.svelte.ts';
  import { i18n } from '#lib/i18n.svelte.ts';
  import type { DecodedTrain_Serialize as DecodedTrain } from '#lib/ipc/index.ts';
  import { m } from '#lib/paraglide/messages.js';
  import { familyName, regionMeaning, supplierLabel } from './labels.ts';

  let { train }: { train: DecodedTrain } = $props();

  function withMeaning(region: string): string {
    const meaning = regionMeaning(region);
    return meaning === undefined ? region : `${region} (${meaning})`;
  }

  const rows = $derived(
    [
      {
        label: m['garage.decoded_family'](),
        value: familyName(catalog.family(train.family), train.family, i18n.current),
        mono: false
      },
      { label: m['garage.decoded_supplier'](), value: supplierLabel(train.supplier), mono: false },
      train.region === null
        ? null
        : {
            label: m['garage.decoded_region'](),
            value: withMeaning(train.region),
            mono: false
          },
      train.brand === null
        ? null
        : { label: m['garage.decoded_brand'](), value: train.brand, mono: true },
      train.platform === null
        ? null
        : { label: m['garage.decoded_platform'](), value: train.platform, mono: true },
      train.build === null
        ? null
        : { label: m['garage.decoded_build'](), value: train.build, mono: true },
      train.raw_parts.length === 0
        ? null
        : { label: m['garage.decoded_raw'](), value: train.raw_parts.join('_'), mono: true }
    ].filter((row) => row !== null)
  );
</script>

<dl aria-label={m['garage.decoded_label']()}>
  {#each rows as row (row.label)}
    <div>
      <dt>{row.label}</dt>
      <dd class:mono={row.mono}>{row.value}</dd>
    </div>
  {/each}
</dl>

<style>
  dl {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(var(--space-16) * 3), 1fr));
    gap: var(--space-3) var(--space-6);
    margin: 0;
  }

  dt {
    color: var(--color-text-muted);
    font-size: var(--font-size-xs);
    line-height: var(--line-height-xs);
  }

  dd {
    margin: 0;
    font-size: var(--font-size-sm);
    line-height: var(--line-height-sm);
    font-weight: var(--weight-medium);
  }

  .mono {
    font-family: var(--font-mono);
  }
</style>
