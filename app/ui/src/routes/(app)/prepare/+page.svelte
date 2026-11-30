<script lang="ts">
  import EmptyState from '#lib/components/EmptyState.svelte';
  import Page from '#lib/components/Page.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import Icon from '@lucide/svelte/icons/list-checks';
</script>

<Page title={m['nav.prepare']()} subtitle={m['prepare.subtitle']()}>
  <EmptyState icon={Icon} title={m['prepare.empty_title']()} body={m['prepare.empty_body']()} />
</Page>
