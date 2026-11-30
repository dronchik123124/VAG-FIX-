<script lang="ts">
  import EmptyState from '#lib/components/EmptyState.svelte';
  import Page from '#lib/components/Page.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import Icon from '@lucide/svelte/icons/hard-drive';
</script>

<Page title={m['nav.drives']()} subtitle={m['drives.subtitle']()}>
  <EmptyState icon={Icon} title={m['drives.empty_title']()} body={m['drives.empty_body']()} />
</Page>
