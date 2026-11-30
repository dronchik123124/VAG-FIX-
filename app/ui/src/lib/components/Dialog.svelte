<script lang="ts">
  import X from '@lucide/svelte/icons/x';
  import { m } from '#lib/paraglide/messages.js';
  import { tick, type Snippet } from 'svelte';
  import IconButton from './IconButton.svelte';

  interface Props {
    open: boolean;
    title: string;
    description?: string;
    /** Called for Escape, the close button and a click on the backdrop. */
    onclose: () => void;
    children?: Snippet;
    actions?: Snippet;
  }

  let { open, title, description, onclose, children, actions }: Props = $props();

  const id = $props.id();
  let panel = $state<HTMLDivElement>();

  const FOCUSABLE =
    'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

  function focusable(): HTMLElement[] {
    return panel ? [...panel.querySelectorAll<HTMLElement>(FOCUSABLE)] : [];
  }

  $effect(() => {
    if (!open) return;
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    void tick().then(() => {
      // Start on the first control after the close button, so Enter does not dismiss by accident.
      const items = focusable();
      (items[1] ?? items[0] ?? panel)?.focus();
    });
    return () => previous?.focus();
  });

  function onkeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.stopPropagation();
      onclose();
      return;
    }
    if (event.key !== 'Tab') return;
    const items = focusable();
    const first = items[0];
    const last = items[items.length - 1];
    if (!first || !last) {
      event.preventDefault();
      return;
    }
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first.focus();
    }
  }
</script>

{#if open}
  <div class="backdrop">
    <!-- The backdrop click is a mouse shortcut; Escape and the close button cover the keyboard. -->
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="scrim" onclick={onclose}></div>
    <div
      bind:this={panel}
      class="dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby={`${id}-title`}
      aria-describedby={description ? `${id}-description` : undefined}
      tabindex="-1"
      {onkeydown}
    >
      <header>
        <h2 id={`${id}-title`}>{title}</h2>
        <IconButton icon={X} label={m['common.close']()} size="sm" onclick={onclose} />
      </header>
      {#if description}
        <p class="description" id={`${id}-description`}>{description}</p>
      {/if}
      {#if children}
        <div class="content">{@render children()}</div>
      {/if}
      {#if actions}
        <footer>{@render actions()}</footer>
      {/if}
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: var(--space-6);
  }

  .scrim {
    position: absolute;
    inset: 0;
    background: var(--color-scrim);
  }

  .dialog {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    width: 100%;
    max-width: calc(var(--reading-max-width) * 0.75);
    max-height: 100%;
    overflow-y: auto;
    padding: var(--space-6);
    border: thin solid var(--color-border-subtle);
    border-radius: var(--radius-xl);
    background: var(--color-bg);
    box-shadow: var(--shadow-overlay);
  }

  .dialog:focus {
    outline: none;
  }

  header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-4);
  }

  h2 {
    font-size: var(--font-size-lg);
    line-height: var(--line-height-lg);
    font-weight: var(--weight-semibold);
  }

  .description {
    color: var(--color-text-muted);
  }

  footer {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
  }
</style>
