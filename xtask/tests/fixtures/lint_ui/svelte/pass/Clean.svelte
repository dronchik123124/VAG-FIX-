<script lang="ts">
  import { m } from '#lib/paraglide/messages.js';
  let { count, open }: { count: number; open: boolean } = $props();
  const label = 'Not checked inside script';
</script>

<!-- A comment with words is not shown to the user. -->
<h1>{m.title()}</h1>
<button aria-label={m.close()} onclick={() => (open = count > 1 && count < 5)}>
  {#if open}{m.hide()}{:else}{m.show()}{/if}
</button>
<p class="hint" id="count-hint" data-testid="hint">{count} / {count * 2}&nbsp;%</p>
<Field label={m.train()} {label} />
<!-- lint-ui-ignore -->
<code>metainfo2.txt</code>

<style>
  .hint::after {
    content: 'not markup';
  }
</style>
