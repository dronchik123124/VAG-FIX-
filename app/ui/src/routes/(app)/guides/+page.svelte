<script lang="ts">
  import EmptyState from '#lib/components/EmptyState.svelte';
  import Page from '#lib/components/Page.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import Icon from '@lucide/svelte/icons/book-open';
</script>

<Page title={m['nav.guides']()} subtitle={m['guides.subtitle']()}>
  <EmptyState icon={Icon} title={m['guides.empty_title']()} body={m['guides.empty_body']()} />
</Page>
