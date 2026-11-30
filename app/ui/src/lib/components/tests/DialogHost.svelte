<!-- lint-ui-ignore-file: test fixture -->
<script lang="ts">
  import Dialog from '../Dialog.svelte';

  let { onclose }: { onclose?: () => void } = $props();
  let open = $state(false);
</script>

<button type="button" onclick={() => (open = true)}>open</button>
<Dialog
  {open}
  title="Format drive"
  description="Erases the drive."
  onclose={() => {
    open = false;
    onclose?.();
  }}
>
  <input aria-label="name" />
  {#snippet actions()}
    <button type="button">confirm</button>
  {/snippet}
</Dialog>
