<script lang="ts" generics="Row extends Record<string, string | number>">
  interface Column {
    key: Extract<keyof Row, string>;
    label: string;
    /** Right-aligned with tabular figures, for sizes and counts. */
    numeric?: boolean;
    mono?: boolean;
  }

  interface Props {
    caption: string;
    columns: Column[];
    rows: Row[];
    /** Stable key per row for keyed updates. */
    rowKey: (row: Row) => string;
  }

  let { caption, columns, rows, rowKey }: Props = $props();
</script>

<div class="wrapper">
  <table>
    <caption class="visually-hidden">{caption}</caption>
    <thead>
      <tr>
        {#each columns as column (column.key)}
          <th scope="col" class:numeric={column.numeric}>{column.label}</th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each rows as row (rowKey(row))}
        <tr>
          {#each columns as column (column.key)}
            <td class:numeric={column.numeric} class:mono={column.mono}>{row[column.key]}</td>
          {/each}
        </tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .wrapper {
    overflow-x: auto;
    border: thin solid var(--color-border-subtle);
    border-radius: var(--radius-lg);
  }

  table {
    width: 100%;
    border-collapse: collapse;
  }

  th,
  td {
    padding: var(--space-2) var(--space-3);
    text-align: left;
    border-bottom: thin solid var(--color-border-subtle);
  }

  tbody tr:last-child td {
    border-bottom: none;
  }

  th {
    background: var(--color-bg-subtle);
    color: var(--color-text-muted);
    font-size: var(--font-size-xs);
    line-height: var(--line-height-xs);
    font-weight: var(--weight-medium);
  }

  .numeric {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .mono {
    font-family: var(--font-mono);
    font-size: var(--font-size-sm);
    line-height: var(--line-height-sm);
  }
</style>
