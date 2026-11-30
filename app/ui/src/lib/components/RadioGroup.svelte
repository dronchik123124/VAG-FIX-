<script lang="ts" generics="T extends string">
  interface Option {
    value: T;
    label: string;
    hint?: string;
    disabled?: boolean;
  }

  interface Props {
    legend: string;
    options: Option[];
    value: T;
    name?: string;
    onchange?: (value: T) => void;
  }

  let { legend, options, value = $bindable(), name, onchange }: Props = $props();

  const id = $props.id();
</script>

<!-- Native radios give the standard arrow-key behaviour for free. -->
<fieldset>
  <legend>{legend}</legend>
  {#each options as option (option.value)}
    <label class="option" class:disabled={option.disabled}>
      <input
        type="radio"
        name={name ?? id}
        value={option.value}
        disabled={option.disabled}
        bind:group={value}
        onchange={() => onchange?.(option.value)}
      />
      <span class="text">
        <span>{option.label}</span>
        {#if option.hint}
          <span class="hint">{option.hint}</span>
        {/if}
      </span>
    </label>
  {/each}
</fieldset>

<style>
  fieldset {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    border: none;
  }

  legend {
    margin-bottom: var(--space-1);
    padding: 0;
    font-size: var(--font-size-sm);
    line-height: var(--line-height-sm);
    font-weight: var(--weight-medium);
  }

  .option {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    cursor: pointer;
  }

  input {
    appearance: none;
    flex-shrink: 0;
    width: var(--space-4);
    height: var(--space-4);
    margin: var(--space-0-5) 0 0;
    border: thin solid var(--color-border-hover);
    border-radius: 50%;
    background: var(--color-bg);
    cursor: inherit;
    transition: border-color var(--duration-fast) var(--ease-out);
  }

  input:checked {
    border: var(--space-1) solid var(--color-accent);
  }

  .text {
    display: flex;
    flex-direction: column;
  }

  .hint {
    color: var(--color-text-muted);
    font-size: var(--font-size-sm);
    line-height: var(--line-height-sm);
  }

  .disabled {
    cursor: not-allowed;
    color: var(--color-text-muted);
  }

  .disabled input {
    background: var(--color-element);
    border-color: var(--color-border-subtle);
  }
</style>
