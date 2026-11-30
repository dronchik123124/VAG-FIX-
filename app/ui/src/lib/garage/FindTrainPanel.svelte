<script lang="ts">
  import { resolve } from '$app/paths';
  import { i18n } from '#lib/i18n.svelte.ts';
  import {
    commands,
    inTauri,
    type Brand,
    type Procedure_Serialize as Procedure
  } from '#lib/ipc/index.ts';
  import Button from '#lib/components/Button.svelte';
  import { openExternal } from '#lib/external.ts';
  import { m } from '#lib/paraglide/messages.js';

  import ExternalLink from '@lucide/svelte/icons/external-link';

  let { brand }: { brand: Brand | null } = $props();

  let procedure = $state<Procedure | null>(null);

  $effect(() => {
    const wanted = brand;
    if (!inTauri) return;
    let current = true;
    void commands.findTrainProcedure(wanted).then((found) => {
      if (current) procedure = found;
    });
    return () => {
      current = false;
    };
  });
</script>

{#if procedure}
  <h3>{procedure.title[i18n.current]}</h3>
  <ol>
    {#each procedure.steps as step (step.id)}
      <li>
        <p>{step.text[i18n.current]}</p>
        {#if step.menu && step.menu.length > 0}
          <!-- Menu names are shown exactly as the unit writes them. -->
          <p class="menu">{step.menu.join(' > ')}</p>
        {/if}
        {#if step.detail}
          <p class="detail">{step.detail[i18n.current]}</p>
        {/if}
      </li>
    {/each}
  </ol>
  <div class="sources">
    <span>{m['garage.where_sources']()}</span>
    {#each procedure.sources as source, index (source.url)}
      <Button
        variant="ghost"
        size="sm"
        icon={ExternalLink}
        onclick={() => void openExternal(source.url)}
      >
        {m['garage.where_source']({ number: String(index + 1) })}
      </Button>
    {/each}
  </div>
{:else}
  <p>{m['garage.where_generic']()}</p>
  <p><a href={resolve('/(app)/guides')}>{m['garage.where_open_guides']()}</a></p>
{/if}

<style>
  h3 {
    margin: 0 0 var(--space-2);
    font-size: var(--font-size-sm);
    line-height: var(--line-height-sm);
    font-weight: var(--weight-semibold);
  }

  ol {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding-left: var(--space-5);
  }

  p {
    margin: 0;
    font-size: var(--font-size-sm);
    line-height: var(--line-height-sm);
  }

  .menu {
    font-family: var(--font-mono);
  }

  .detail,
  .sources {
    color: var(--color-text-muted);
  }

  .sources {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    margin-top: var(--space-3);
    font-size: var(--font-size-sm);
    line-height: var(--line-height-sm);
  }

  a {
    color: var(--color-accent-text);
  }
</style>
