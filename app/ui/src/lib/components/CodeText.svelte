<script lang="ts">
  import Check from '@lucide/svelte/icons/check';
  import Copy from '@lucide/svelte/icons/copy';
  import { m } from '#lib/paraglide/messages.js';
  import IconButton from './IconButton.svelte';

  interface Props {
    value: string;
  }

  let { value }: Props = $props();

  let copied = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  async function copy() {
    await navigator.clipboard.writeText(value);
    copied = true;
    clearTimeout(timer);
    timer = setTimeout(() => (copied = false), 1500);
  }
</script>

<span class="code-text">
  <code>{value}</code>
  <IconButton
    icon={copied ? Check : Copy}
    label={copied ? m['common.copied']() : m['common.copy']()}
    size="sm"
    onclick={() => void copy()}
  />
</span>

<style>
  .code-text {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    max-width: 100%;
    padding-left: var(--space-2);
    border: thin solid var(--color-border-subtle);
    border-radius: var(--radius-sm);
    background: var(--color-bg-subtle);
  }

  code {
    overflow-wrap: anywhere;
    font-size: var(--font-size-sm);
    line-height: var(--line-height-sm);
  }
</style>
