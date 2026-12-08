<script lang="ts">
    import { untrack } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import Modal from '#lib/components/Modal.svelte';
    import type { TableGrid } from '#lib/ts/editor/table-grid';

    const MAX_ROWS = 100;
    const MAX_COLUMNS = 20;

    let { grid: initialGrid, editing, onSave, onClose }: {
        grid: TableGrid;
        editing: boolean;
        onSave: (grid: TableGrid) => void;
        onClose: () => void;
    } = $props();

    let rows = $state(untrack(() => initialGrid.rows.map((row) => [...row])));
    let hasHeader = $state(untrack(() => initialGrid.headerRows > 0));

    let columnCount = $derived(Math.max(1, ...rows.map((row) => row.length)));

    const iconButton = 'flex h-6 w-6 items-center justify-center rounded text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)] disabled:opacity-30';
    const cellInput = 'w-full min-w-[6rem] rounded border border-[var(--color-line)] bg-[var(--color-surface)] px-2 py-1 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none';

    function addRow(after: number) {
        if (rows.length >= MAX_ROWS) return;
        rows.splice(after + 1, 0, Array(columnCount).fill(''));
    }

    function removeRow(index: number) {
        if (rows.length > 1) rows.splice(index, 1);
    }

    function addColumn(after: number) {
        if (columnCount >= MAX_COLUMNS) return;
        for (const row of rows) row.splice(after + 1, 0, '');
    }

    function removeColumn(index: number) {
        if (columnCount <= 1) return;
        for (const row of rows) row.splice(index, 1);
    }

    function save(event: SubmitEvent) {
        event.preventDefault();
        onSave({ syntax: initialGrid.syntax, headerRows: hasHeader ? 1 : 0, rows: rows.map((row) => [...row]) });
    }
</script>

<Modal title={editing ? 'Edit table' : 'New table'} icon="mdi:table-edit" width="max-w-4xl" onclose={onClose}>
    <form id="table-editor-form" onsubmit={save} class="flex flex-col gap-3">
        <div class="max-h-[60vh] overflow-auto">
            <table class="border-separate border-spacing-1">
                <thead>
                    <tr>
                        <th></th>
                        {#each Array.from({ length: columnCount }, (_, index) => index) as column (column)}
                            <th class="text-center">
                                <div class="flex justify-center gap-0.5">
                                    <button type="button" class={iconButton} title="Add a column after this one" onclick={() => addColumn(column)} disabled={columnCount >= MAX_COLUMNS}>
                                        <Icon icon="mdi:table-column-plus-after" class="text-sm" />
                                    </button>
                                    <button type="button" class={iconButton} title="Remove this column" onclick={() => removeColumn(column)} disabled={columnCount <= 1}>
                                        <Icon icon="mdi:table-column-remove" class="text-sm" />
                                    </button>
                                </div>
                            </th>
                        {/each}
                    </tr>
                </thead>
                <tbody>
                    {#each rows as row, rowIndex (rowIndex)}
                        <tr>
                            <td class="whitespace-nowrap">
                                <div class="flex gap-0.5">
                                    <button type="button" class={iconButton} title="Add a row below" onclick={() => addRow(rowIndex)} disabled={rows.length >= MAX_ROWS}>
                                        <Icon icon="mdi:table-row-plus-after" class="text-sm" />
                                    </button>
                                    <button type="button" class={iconButton} title="Remove this row" onclick={() => removeRow(rowIndex)} disabled={rows.length <= 1}>
                                        <Icon icon="mdi:table-row-remove" class="text-sm" />
                                    </button>
                                </div>
                            </td>
                            {#each row as _, columnIndex (columnIndex)}
                                <td>
                                    <input
                                        bind:value={row[columnIndex]}
                                        aria-label="Row {rowIndex + 1}, column {columnIndex + 1}"
                                        class="{cellInput} {hasHeader && rowIndex === 0 ? 'font-semibold' : ''}"
                                    />
                                </td>
                            {/each}
                        </tr>
                    {/each}
                </tbody>
            </table>
        </div>
        <label class="flex items-center gap-2 text-sm text-[var(--color-ink-muted)]">
            <input type="checkbox" bind:checked={hasHeader} class="rounded border-[var(--color-line)]" />
            First row is a header
        </label>
        <p class="text-xs text-[var(--color-ink-muted)]">Cells hold {initialGrid.syntax === 'latex' ? 'LaTeX' : 'Typst markup'}, so formatting such as {initialGrid.syntax === 'latex' ? '\\textbf{bold}' : '*bold*'} works.</p>
    </form>
    {#snippet footer()}
        <button type="button" onclick={onClose} class="rounded-md px-3 py-1.5 text-sm text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">Cancel</button>
        <button type="submit" form="table-editor-form" class="rounded-md bg-[var(--color-accent)] px-3 py-1.5 text-sm font-semibold text-white hover:opacity-90">{editing ? 'Update table' : 'Insert table'}</button>
    {/snippet}
</Modal>
