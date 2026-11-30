<script lang="ts">
  import CircleAlert from '@lucide/svelte/icons/circle-alert';
  import CircleCheck from '@lucide/svelte/icons/circle-check';
  import Info from '@lucide/svelte/icons/info';
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import type { Snippet } from 'svelte';

  interface Props {
    tone?: 'info' | 'success' | 'warning' | 'danger';
    title: string;
    children?: Snippet;
    action?: Snippet;
  }

  let { tone = 'info', title, children, action }: Props = $props();

  const icons = { info: Info, success: CircleCheck, warning: TriangleAlert, danger: CircleAlert };
  const Icon = $derived(icons[tone]);
</script>

<!-- Warnings and errors interrupt screen readers; info and success wait their turn. -->
<div class={['alert', tone]} role={tone === 'warning' || tone === 'danger' ? 'alert' : 'status'}>
  <span class="icon"><Icon size={16} strokeWidth={1.75} aria-hidden="true" /></span>
  <div class="body">
    <p class="title">{title}</p>
    {#if children}
      <div class="text">{@render children()}</div>
    {/if}
    {#if action}
      <div class="action">{@render action()}</div>
    {/if}
  </div>
</div>

<style>
  .alert {
    display: flex;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    border: thin solid;
    border-radius: var(--radius-md);
  }

  .icon {
    display: flex;
    padding-top: var(--space-0-5);
  }

  .body {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
  }

  .title {
    margin: 0;
    font-weight: var(--weight-semibold);
    color: var(--color-text);
  }

  .text {
    color: var(--color-text);
  }

  .action {
    margin-top: var(--space-2);
  }

  .info {
    background: var(--color-info-subtle);
    border-color: var(--color-info-border);
    color: var(--color-info-text);
  }

  .success {
    background: var(--color-success-subtle);
    border-color: var(--color-success-border);
    color: var(--color-success-text);
  }

  .warning {
    background: var(--color-warning-subtle);
    border-color: var(--color-warning-border);
    color: var(--color-warning-text);
  }

  .danger {
    background: var(--color-danger-subtle);
    border-color: var(--color-danger-border);
    color: var(--color-danger-text);
  }
</style>
