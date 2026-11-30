<script lang="ts" generics="T extends string">
  import ChevronDown from '@lucide/svelte/icons/chevron-down';

  interface Option {
    value: T;
    label: string;
  }

  interface Props {
    options: Option[];
    value: T;
    label: string;
    hint?: string;
    error?: string;
    disabled?: boolean;
    onchange?: (value: T) => void;
  }

  let {
    options,
    value = $bindable(),
    label,
    hint,
    error,
    disabled = false,
    onchange
  }: Props = $props();

  const id = $props.id();
  const describedBy = $derived(
    [error ? `${id}-error` : null, hint ? `${id}-hint` : null].filter(Boolean).join(' ') ||
      undefined
  );
</script>

<div class="field">
  <label for={id}>{label}</label>
  <div class="control">
    <select
      {id}
      {disabled}
      bind:value
      aria-invalid={error ? true : undefined}
      aria-describedby={describedBy}
      onchange={() => onchange?.(value)}
    >
      {#each options as option (option.value)}
        <option value={option.value}>{option.label}</option>
      {/each}
    </select>
    <ChevronDown class="chevron" size={16} strokeWidth={1.75} aria-hidden="true" />
  </div>
  {#if hint}
    <p class="hint" id={`${id}-hint`}>{hint}</p>
  {/if}
  {#if error}
    <p class="error" id={`${id}-error`}>{error}</p>
  {/if}
</div>

<style>
  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  label {
    font-size: var(--font-size-sm);
    line-height: var(--line-height-sm);
    font-weight: var(--weight-medium);
  }

  .control {
    position: relative;
    display: inline-flex;
    align-items: center;
  }

  select {
    appearance: none;
    width: 100%;
    min-height: var(--space-8);
    padding: 0 var(--space-8) 0 var(--space-3);
    border: thin solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-bg);
    font-size: var(--font-size-base);
    line-height: var(--line-height-base);
    cursor: pointer;
    transition: border-color var(--duration-fast) var(--ease-out);
  }

  select:hover:not(:disabled) {
    border-color: var(--color-border-hover);
  }

  select:disabled {
    cursor: not-allowed;
    color: var(--color-text-muted);
    background: var(--color-bg-subtle);
  }

  select[aria-invalid='true'] {
    border-color: var(--color-danger-border);
  }

  .control :global(.chevron) {
    position: absolute;
    right: var(--space-3);
    pointer-events: none;
    color: var(--color-text-muted);
  }

  .hint,
  .error {
    font-size: var(--font-size-xs);
    line-height: var(--line-height-xs);
  }

  .hint {
    color: var(--color-text-muted);
  }

  .error {
    color: var(--color-danger-text);
  }
</style>
