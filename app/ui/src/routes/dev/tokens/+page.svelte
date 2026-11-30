<!-- lint-ui-ignore-file: developer reference page, answers 404 in release builds -->
<script lang="ts">
  import tokensCss from '#lib/styles/tokens.css?raw';
  import { parseTokens, resolveToken } from '#lib/styles/tokens.ts';
  import { theme } from '#lib/theme.svelte.ts';

  const tokens = parseTokens(tokensCss);
  const names = [...tokens.keys()];
  const byPrefix = (prefix: string) => names.filter((n) => n.startsWith(prefix));

  const colors = byPrefix('--color-');
  const spaces = byPrefix('--space-');
  const sizes = byPrefix('--font-size-').map((n) => n.replace('--font-size-', ''));
  const weights = byPrefix('--weight-');
  const radii = byPrefix('--radius-');
  const other = names.filter(
    (n) =>
      !/^--(color|space|font-size|line-height|weight|radius|slate|blue|green|amber|red|white)-?/.test(
        n
      )
  );

  const themes = ['system', 'light', 'dark'] as const;
</script>

<div class="page">
  <header>
    <h1>tokens.css</h1>
    <div class="toggle" role="group" aria-label="theme">
      {#each themes as option (option)}
        <button
          type="button"
          aria-pressed={theme.current === option}
          onclick={() => void theme.set(option)}
        >
          {option}
        </button>
      {/each}
    </div>
  </header>

  <section>
    <h2>color</h2>
    <div class="swatches">
      {#each colors as name (name)}
        <div class="swatch">
          <div class="chip" style:background={`var(${name})`}></div>
          <code>{name}</code>
          <code class="muted">
            {resolveToken(tokens, name, 'light')} / {resolveToken(tokens, name, 'dark')}
          </code>
        </div>
      {/each}
    </div>
  </section>

  <section>
    <h2>space</h2>
    {#each spaces as name (name)}
      <div class="row">
        <code>{name}</code>
        <div class="bar" style:width={`var(${name})`}></div>
        <code class="muted">{tokens.get(name)}</code>
      </div>
    {/each}
  </section>

  <section>
    <h2>type</h2>
    {#each sizes as size (size)}
      <div class="row">
        <code>{size}</code>
        <span
          style:font-size={`var(--font-size-${size})`}
          style:line-height={`var(--line-height-${size})`}
        >
          Aa Бб 0123456789
        </span>
        <code class="muted">
          {tokens.get(`--font-size-${size}`)}/{tokens.get(`--line-height-${size}`)}
        </code>
      </div>
    {/each}
    {#each weights as name (name)}
      <div class="row">
        <code>{name}</code>
        <span style:font-weight={`var(${name})`}>Aa Бб 0123456789</span>
      </div>
    {/each}
    <div class="row">
      <code>--font-mono</code>
      <span class="mono">MHI2_ER_VWG11_P3301</span>
    </div>
  </section>

  <section>
    <h2>radius</h2>
    <div class="swatches">
      {#each radii as name (name)}
        <div class="swatch">
          <div class="chip" style:border-radius={`var(${name})`}></div>
          <code>{name}</code>
        </div>
      {/each}
      <div class="swatch">
        <div class="chip overlay"></div>
        <code>--shadow-overlay</code>
      </div>
    </div>
  </section>

  <section>
    <h2>other</h2>
    {#each other as name (name)}
      <div class="row">
        <code>{name}</code>
        <code class="muted">{tokens.get(name)}</code>
      </div>
    {/each}
  </section>
</div>

<style>
  .page {
    padding: var(--space-8);
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  h1 {
    font-size: var(--font-size-xl);
    line-height: var(--line-height-xl);
    font-weight: var(--weight-semibold);
  }

  h2 {
    font-size: var(--font-size-md);
    line-height: var(--line-height-md);
    font-weight: var(--weight-semibold);
    margin-bottom: var(--space-3);
  }

  .toggle {
    display: flex;
    gap: var(--space-1);
  }

  .toggle button {
    padding: var(--space-1) var(--space-3);
    border: thin solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-bg);
    cursor: pointer;
  }

  .toggle button[aria-pressed='true'] {
    background: var(--color-element-active);
  }

  .swatches {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(var(--sidebar-width), 1fr));
    gap: var(--space-4);
  }

  .swatch {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .chip {
    height: var(--space-12);
    border: thin solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    background: var(--color-bg-subtle);
  }

  .overlay {
    box-shadow: var(--shadow-overlay);
    border-radius: var(--radius-xl);
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    padding: var(--space-1) 0;
  }

  .row > code:first-child {
    width: var(--sidebar-width);
    flex-shrink: 0;
  }

  .bar {
    height: var(--space-4);
    background: var(--color-accent);
    border-radius: var(--radius-sm);
  }

  code {
    font-size: var(--font-size-xs);
    line-height: var(--line-height-xs);
  }

  .muted {
    color: var(--color-text-muted);
  }

  .mono {
    font-family: var(--font-mono);
  }
</style>
