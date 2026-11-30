<script lang="ts">
  import EmptyState from '#lib/components/EmptyState.svelte';
  import Page from '#lib/components/Page.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import Icon from '@lucide/svelte/icons/package';
</script>

<Page title={m['nav.library']()} subtitle={m['library.subtitle']()}>
  <EmptyState icon={Icon} title={m['library.empty_title']()} body={m['library.empty_body']()} />
</Page>
