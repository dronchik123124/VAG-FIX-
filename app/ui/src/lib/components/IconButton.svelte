<script lang="ts">
  import type { Component } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import Tooltip from './Tooltip.svelte';

  interface Props extends Omit<HTMLButtonAttributes, 'children'> {
    icon: Component<{ size?: number; strokeWidth?: number; 'aria-hidden'?: 'true' }>;
    /** Accessible name and tooltip text. */
    label: string;
    size?: 'sm' | 'md';
  }

  let { icon: Icon, label, size = 'md', type = 'button', ...rest }: Props = $props();
</script>

<Tooltip text={label} decorative>
  <button {...rest} {type} class={['icon-button', size]} aria-label={label}>
    <Icon size={16} strokeWidth={1.75} aria-hidden="true" />
  </button>
</Tooltip>

<style>
  .icon-button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 0;
    border: thin solid transparent;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--color-text-muted);
    cursor: pointer;
    transition:
      background-color var(--duration-fast) var(--ease-out),
      color var(--duration-fast) var(--ease-out);
  }

  .md {
    width: calc(var(--space-8) + var(--space-1));
    height: calc(var(--space-8) + var(--space-1));
  }

  .sm {
    width: calc(var(--space-6) + var(--space-1));
    height: calc(var(--space-6) + var(--space-1));
  }

  .icon-button:hover:not(:disabled) {
    background: var(--color-element-hover);
    color: var(--color-text);
  }

  .icon-button:disabled {
    cursor: not-allowed;
    color: var(--color-border-hover);
  }
</style>
