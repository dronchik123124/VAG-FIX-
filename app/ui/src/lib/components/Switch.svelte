<script lang="ts">
  interface Props {
    label: string;
    checked?: boolean;
    disabled?: boolean;
    onchange?: (checked: boolean) => void;
  }

  let { label, checked = $bindable(false), disabled = false, onchange }: Props = $props();

  const id = $props.id();

  function toggle() {
    checked = !checked;
    onchange?.(checked);
  }
</script>

<div class="switch" class:disabled>
  <!-- A button with role=switch: Enter and Space toggle it natively. -->
  <button
    type="button"
    role="switch"
    aria-checked={checked}
    aria-labelledby={`${id}-label`}
    {disabled}
    onclick={toggle}
  >
    <span class="thumb"></span>
  </button>
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <span
    id={`${id}-label`}
    onclick={() => {
      if (!disabled) toggle();
    }}
  >
    {label}
  </span>
</div>

<style>
  .switch {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }

  .switch span[id] {
    cursor: pointer;
  }

  button {
    position: relative;
    flex-shrink: 0;
    width: var(--space-8);
    height: var(--space-5);
    padding: 0;
    border: none;
    border-radius: var(--space-5);
    background: var(--color-border);
    cursor: pointer;
    transition: background-color var(--duration-fast) var(--ease-out);
  }

  button[aria-checked='true'] {
    background: var(--color-accent-solid);
  }

  .thumb {
    position: absolute;
    top: var(--space-0-5);
    left: var(--space-0-5);
    width: var(--space-4);
    height: var(--space-4);
    border-radius: 50%;
    background: var(--color-on-accent);
    transition: transform var(--duration-fast) var(--ease-out);
  }

  button[aria-checked='true'] .thumb {
    transform: translateX(var(--space-3));
  }

  .disabled,
  .disabled span[id],
  .disabled button {
    cursor: not-allowed;
    color: var(--color-text-muted);
  }

  .disabled button {
    background: var(--color-element-active);
  }
</style>
