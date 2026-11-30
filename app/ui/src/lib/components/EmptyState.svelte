<script lang="ts">
  import type { Component, Snippet } from 'svelte';

  interface Props {
    icon: Component<{ size?: number; strokeWidth?: number; 'aria-hidden'?: 'true' }>;
    title: string;
    body: string;
    action?: Snippet;
  }

  let { icon: Icon, title, body, action }: Props = $props();
</script>

<div class="empty">
  <div class="icon"><Icon size={24} strokeWidth={1.75} aria-hidden="true" /></div>
  <h2>{title}</h2>
  <p>{body}</p>
  {#if action}
    <div class="action">{@render action()}</div>
  {/if}
</div>

<style>
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-12) var(--space-6);
    text-align: center;
    border: thin dashed var(--color-border-subtle);
    border-radius: var(--radius-lg);
  }

  .icon {
    display: flex;
    margin-bottom: var(--space-2);
    color: var(--color-text-muted);
  }

  h2 {
    font-size: var(--font-size-md);
    line-height: var(--line-height-md);
    font-weight: var(--weight-semibold);
  }

  p {
    max-width: var(--reading-max-width);
    color: var(--color-text-muted);
  }

  .action {
    margin-top: var(--space-2);
  }
</style>
