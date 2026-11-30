<script lang="ts">
  import type { Snippet } from 'svelte';

  interface TriggerProps {
    'aria-describedby'?: string;
  }

  interface Props {
    text: string;
    /**
     * Set when the trigger already has the same text as its accessible name
     * (icon buttons), so screen readers do not hear it twice.
     */
    decorative?: boolean;
    children: Snippet<[TriggerProps]>;
  }

  let { text, decorative = false, children }: Props = $props();

  const id = $props.id();
  let open = $state(false);

  const show = () => (open = true);
  const hide = () => (open = false);
</script>

<!-- Listens for bubbling events from the focusable trigger inside; the wrapper itself is not interactive. -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<span
  class="tooltip-anchor"
  onmouseenter={show}
  onmouseleave={hide}
  onfocusin={show}
  onfocusout={hide}
  onkeydown={(event) => {
    if (event.key === 'Escape') hide();
  }}
>
  {@render children(decorative ? {} : { 'aria-describedby': id })}
  <span
    {id}
    class="tooltip"
    class:open
    role={decorative ? undefined : 'tooltip'}
    aria-hidden={decorative || undefined}
  >
    {text}
  </span>
</span>

<style>
  .tooltip-anchor {
    position: relative;
    display: inline-flex;
  }

  .tooltip {
    position: absolute;
    bottom: calc(100% + var(--space-1));
    left: 50%;
    z-index: 20;
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-sm);
    background: var(--color-text);
    color: var(--color-bg);
    font-size: var(--font-size-xs);
    line-height: var(--line-height-xs);
    white-space: nowrap;
    pointer-events: none;
    opacity: 0;
    transform: translateX(-50%);
    transition: opacity var(--duration-fast) var(--ease-out);
  }

  .tooltip.open {
    opacity: 1;
  }
</style>
