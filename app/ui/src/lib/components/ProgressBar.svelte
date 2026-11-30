<script lang="ts">
  interface Props {
    label: string;
    /** 0..max; leave out for an indeterminate bar. */
    value?: number;
    max?: number;
    /** Text for screen readers, such as "1.2 GB of 4.0 GB". */
    valueText?: string;
  }

  let { label, value, max = 100, valueText }: Props = $props();

  const percent = $derived(
    value === undefined ? undefined : Math.min(100, Math.max(0, (value / max) * 100))
  );
</script>

<div
  class="track"
  role="progressbar"
  aria-label={label}
  aria-valuemin={0}
  aria-valuemax={max}
  aria-valuenow={value}
  aria-valuetext={valueText}
>
  {#if percent === undefined}
    <div class="bar indeterminate"></div>
  {:else}
    <div class="bar" style:width={`${String(percent)}%`}></div>
  {/if}
</div>

<style>
  .track {
    position: relative;
    height: var(--space-2);
    overflow: hidden;
    border-radius: var(--radius-sm);
    background: var(--color-element-active);
  }

  .bar {
    height: 100%;
    background: var(--color-accent);
    border-radius: inherit;
    transition: width var(--duration-normal) var(--ease-out);
  }

  .indeterminate {
    position: absolute;
    width: 40%;
    animation: slide calc(var(--duration-normal) * 7) var(--ease-out) infinite;
  }

  @keyframes slide {
    from {
      left: -40%;
    }

    to {
      left: 100%;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .indeterminate {
      left: 30%;
      animation: none;
    }
  }
</style>
