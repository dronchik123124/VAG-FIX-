<script lang="ts">
  import type { HTMLInputAttributes } from 'svelte/elements';

  interface Props extends Omit<HTMLInputAttributes, 'value'> {
    label: string;
    value?: string;
    hint?: string;
    error?: string;
    /** For trains, hashes and paths. */
    mono?: boolean;
  }

  let {
    label,
    value = $bindable(''),
    hint,
    error,
    mono = false,
    type = 'text',
    ...rest
  }: Props = $props();

  const id = $props.id();
  const describedBy = $derived(
    [error ? `${id}-error` : null, hint ? `${id}-hint` : null].filter(Boolean).join(' ') ||
      undefined
  );
</script>

<div class="field">
  <label for={id}>{label}</label>
  <input
    {...rest}
    {id}
    {type}
    class:mono
    bind:value
    aria-invalid={error ? true : undefined}
    aria-describedby={describedBy}
    spellcheck={mono ? false : rest.spellcheck}
    autocapitalize={mono ? 'off' : rest.autocapitalize}
  />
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

  input {
    min-height: calc(var(--space-8) + var(--space-1));
    padding: 0 var(--space-3);
    border: thin solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-bg);
    font-size: var(--font-size-base);
    line-height: var(--line-height-base);
    transition: border-color var(--duration-fast) var(--ease-out);
  }

  input::placeholder {
    color: var(--color-text-muted);
  }

  input:hover:not(:disabled) {
    border-color: var(--color-border-hover);
  }

  input:disabled {
    cursor: not-allowed;
    color: var(--color-text-muted);
    background: var(--color-bg-subtle);
  }

  input[aria-invalid='true'] {
    border-color: var(--color-danger-border);
  }

  .mono {
    font-family: var(--font-mono);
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
