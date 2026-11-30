<script lang="ts">
  import EmptyState from '#lib/components/EmptyState.svelte';
  import Page from '#lib/components/Page.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import Icon from '@lucide/svelte/icons/message-square';
</script>

<Page title={m['nav.assistant']()} subtitle={m['assistant.subtitle']()}>
  <EmptyState icon={Icon} title={m['assistant.empty_title']()} body={m['assistant.empty_body']()} />
</Page>
