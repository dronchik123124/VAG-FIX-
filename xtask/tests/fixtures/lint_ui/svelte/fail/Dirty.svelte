<script lang="ts">
  import { m } from '#lib/paraglide/messages.js';
  let { count }: { count: number } = $props();
</script>

<h1>Add car</h1>
<button aria-label="Close">{m.close()}</button>
<input placeholder="Train" />
<p>
  Drives found: {count}
</p>
<span>{m.show()} Сховати</span>
<!-- Props of our components count too. -->
<Field label="Format drive" />
