<script lang="ts">
  import { page } from '$app/state';
  import CarEditor from '#lib/garage/CarEditor.svelte';
</script>

{#key page.params.id}
  <CarEditor id={page.params.id} />
{/key}
