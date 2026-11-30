<!-- lint-ui-ignore-file: developer reference page, answers 404 in release builds -->
<script lang="ts">
  import Download from '@lucide/svelte/icons/download';
  import HardDrive from '@lucide/svelte/icons/hard-drive';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import Alert from '#lib/components/Alert.svelte';
  import Badge from '#lib/components/Badge.svelte';
  import Button from '#lib/components/Button.svelte';
  import Card from '#lib/components/Card.svelte';
  import Checkbox from '#lib/components/Checkbox.svelte';
  import CodeText from '#lib/components/CodeText.svelte';
  import Dialog from '#lib/components/Dialog.svelte';
  import EmptyState from '#lib/components/EmptyState.svelte';
  import IconButton from '#lib/components/IconButton.svelte';
  import ProgressBar from '#lib/components/ProgressBar.svelte';
  import RadioGroup from '#lib/components/RadioGroup.svelte';
  import SegmentedControl from '#lib/components/SegmentedControl.svelte';
  import Select from '#lib/components/Select.svelte';
  import Stepper from '#lib/components/Stepper.svelte';
  import Switch from '#lib/components/Switch.svelte';
  import Table from '#lib/components/Table.svelte';
  import TextField from '#lib/components/TextField.svelte';
  import Tooltip from '#lib/components/Tooltip.svelte';
  import { theme } from '#lib/theme.svelte.ts';

  const variants = ['primary', 'secondary', 'ghost', 'danger'] as const;
  const tones = ['neutral', 'accent', 'success', 'warning', 'danger'] as const;
  const alertTones = ['info', 'success', 'warning', 'danger'] as const;

  let text = $state('');
  let train = $state('MHI2_ER_VWG11_P3301');
  let checked = $state(true);
  let fs = $state<'fat32' | 'exfat'>('fat32');
  let enabled = $state(true);
  let segment = $state<'a' | 'b' | 'c'>('a');
  let region = $state<'eu' | 'us'>('eu');
  let dialogOpen = $state(false);
  let progress = $state(42);
</script>

<div class="page">
  <header>
    <h1>components</h1>
    <SegmentedControl
      label="theme"
      value={theme.current}
      options={[
        { value: 'system', label: 'system' },
        { value: 'light', label: 'light' },
        { value: 'dark', label: 'dark' }
      ]}
      onchange={(value: 'system' | 'light' | 'dark') => void theme.set(value)}
    />
  </header>

  <section>
    <h2>Button</h2>
    {#each ['md', 'sm'] as const as size (size)}
      <div class="row">
        {#each variants as variant (variant)}
          <Button {variant} {size}>{variant}</Button>
        {/each}
        <Button variant="primary" {size} icon={Download}>with icon</Button>
        <Button variant="primary" {size} loading>loading</Button>
        <Button {size} disabled>disabled</Button>
      </div>
    {/each}
  </section>

  <section>
    <h2>IconButton, Tooltip</h2>
    <div class="row">
      <IconButton icon={RefreshCw} label="Refresh" />
      <IconButton icon={Trash2} label="Delete" size="sm" />
      <IconButton icon={Trash2} label="Delete" disabled />
      <Tooltip text="Tooltip on a focusable element">
        {#snippet children(props)}
          <Button {...props}>hover or focus</Button>
        {/snippet}
      </Tooltip>
    </div>
  </section>

  <section>
    <h2>TextField, Select</h2>
    <div class="grid">
      <TextField label="Label" bind:value={text} placeholder="Placeholder" hint="A hint." />
      <TextField label="Train" bind:value={train} mono />
      <TextField label="With error" value="bad" error="This value is not valid." />
      <TextField label="Disabled" value="disabled" disabled />
      <Select
        label="Region"
        bind:value={region}
        options={[
          { value: 'eu', label: 'Europe' },
          { value: 'us', label: 'North America' }
        ]}
        hint="A hint."
      />
      <Select label="Disabled" value="eu" disabled options={[{ value: 'eu', label: 'Europe' }]} />
    </div>
  </section>

  <section>
    <h2>Checkbox, RadioGroup, Switch, SegmentedControl</h2>
    <div class="grid">
      <div class="column">
        <Checkbox label="Checked" bind:checked />
        <Checkbox label="Unchecked" />
        <Checkbox label="Disabled" disabled />
      </div>
      <RadioGroup
        legend="File system"
        bind:value={fs}
        options={[
          { value: 'fat32', label: 'FAT32', hint: 'Needed by MIB2.' },
          { value: 'exfat', label: 'exFAT', disabled: true }
        ]}
      />
      <div class="column">
        <Switch label="Switch" bind:checked={enabled} />
        <Switch label="Disabled" disabled />
      </div>
      <SegmentedControl
        label="Segmented"
        bind:value={segment}
        options={[
          { value: 'a', label: 'First' },
          { value: 'b', label: 'Second' },
          { value: 'c', label: 'Third' }
        ]}
      />
    </div>
  </section>

  <section>
    <h2>Badge</h2>
    <div class="row">
      {#each tones as tone (tone)}
        <Badge {tone}>{tone}</Badge>
      {/each}
    </div>
  </section>

  <section>
    <h2>Alert</h2>
    <div class="column">
      {#each alertTones as tone (tone)}
        <Alert {tone} title={`Alert ${tone}`}>
          One sentence of body text.
          {#snippet action()}
            <Button size="sm">Action</Button>
          {/snippet}
        </Alert>
      {/each}
      <Alert title="Title only" />
    </div>
  </section>

  <section>
    <h2>Card, Dialog</h2>
    <div class="grid">
      <Card title="Card title">
        <p>Card content.</p>
        <div class="row"><Button onclick={() => (dialogOpen = true)}>Open dialog</Button></div>
      </Card>
      <Card><p>Card without a title.</p></Card>
    </div>
    <Dialog
      open={dialogOpen}
      title="Format drive"
      description="All data on the drive will be erased."
      onclose={() => (dialogOpen = false)}
    >
      <TextField label="Type the drive name" />
      {#snippet actions()}
        <Button variant="ghost" onclick={() => (dialogOpen = false)}>Cancel</Button>
        <Button variant="danger" onclick={() => (dialogOpen = false)}>Format</Button>
      {/snippet}
    </Dialog>
  </section>

  <section>
    <h2>ProgressBar</h2>
    <div class="column">
      <ProgressBar label="Determinate" value={progress} valueText={`${String(progress)}%`} />
      <ProgressBar label="Indeterminate" />
      <div class="row">
        <Button size="sm" onclick={() => (progress = Math.max(0, progress - 10))}>-10</Button>
        <Button size="sm" onclick={() => (progress = Math.min(100, progress + 10))}>+10</Button>
      </div>
    </div>
  </section>

  <section>
    <h2>Stepper</h2>
    <Stepper
      label="Steps"
      steps={[
        { label: 'Identify', state: 'done' },
        { label: 'Goal', state: 'done' },
        { label: 'Recipe', state: 'current' },
        { label: 'Download', state: 'upcoming' },
        { label: 'Drives', state: 'upcoming' },
        { label: 'Steps', state: 'upcoming' }
      ]}
    />
  </section>

  <section>
    <h2>Table, CodeText</h2>
    <Table
      caption="Files"
      rowKey={(row: { name: string; size: string }) => row.name}
      columns={[
        { key: 'name', label: 'Name', mono: true },
        { key: 'size', label: 'Size', numeric: true }
      ]}
      rows={[
        { name: 'metainfo2.txt', size: '12 KB' },
        { name: 'Packages/', size: '3.9 GB' }
      ]}
    />
    <div class="row">
      <CodeText value="0f3a9c4e2b7d1f6a8c5e0b3d9f2a7c4e" />
    </div>
  </section>

  <section>
    <h2>EmptyState</h2>
    <EmptyState icon={HardDrive} title="Empty title" body="One sentence of explanation.">
      {#snippet action()}
        <Button variant="primary">Action</Button>
      {/snippet}
    </EmptyState>
  </section>
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
    max-width: var(--content-max-width);
    padding: var(--space-8);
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
    margin-bottom: var(--space-4);
    font-size: var(--font-size-md);
    line-height: var(--line-height-md);
    font-weight: var(--weight-semibold);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    margin-bottom: var(--space-3);
  }

  .column {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-6);
  }
</style>
