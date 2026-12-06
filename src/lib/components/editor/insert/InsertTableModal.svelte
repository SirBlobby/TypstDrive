<script lang="ts">
    import Modal from '#lib/components/Modal.svelte';
    import { buildTable } from '#lib/ts/editor/insert';

    let { onInsert, onClose }: { onInsert: (code: string) => void; onClose: () => void } = $props();

    const gridSize = 8;
    let hoveredRows = $state(3);
    let hoveredColumns = $state(3);
    let withHeader = $state(true);
    let caption = $state('');
    let typedRows = $state(3);
    let typedColumns = $state(3);

    function insertTyped(event: SubmitEvent) {
        event.preventDefault();
        insert(Math.min(Math.max(1, typedRows), 100), Math.min(Math.max(1, typedColumns), 20));
    }

    function insert(rowCount: number, columnCount: number) {
        onInsert(buildTable(rowCount, columnCount, withHeader, caption.trim() || undefined));
    }
</script>

<Modal title="Insert table" icon="mdi:table" width="max-w-sm" onclose={onClose}>
    <div class="flex flex-col items-center gap-3">
        <div class="grid gap-1" style="grid-template-columns: repeat({gridSize}, minmax(0, 1fr));" role="grid" aria-label="Table size">
            {#each Array.from({ length: gridSize * gridSize }, (_, index) => index) as index (index)}
                {@const row = Math.floor(index / gridSize) + 1}
                {@const column = (index % gridSize) + 1}
                <button
                    type="button"
                    aria-label={`${row} by ${column} table`}
                    onmouseenter={() => { hoveredRows = row; hoveredColumns = column; }}
                    onfocus={() => { hoveredRows = row; hoveredColumns = column; }}
                    onclick={() => insert(row, column)}
                    class="h-6 w-6 rounded-sm border transition {row <= hoveredRows && column <= hoveredColumns ? 'border-[var(--color-accent)] bg-[var(--color-accent-soft)]' : 'border-[var(--color-line)] bg-[var(--color-surface)]'}"
                ></button>
            {/each}
        </div>
        <p class="text-sm font-medium tabular-nums text-[var(--color-ink)]">{hoveredRows} rows x {hoveredColumns} columns</p>
        <form onsubmit={insertTyped} class="flex w-full items-end gap-2 border-t border-[var(--color-line)] pt-3">
            <label class="flex flex-col gap-0.5 text-xs text-[var(--color-ink-muted)]">
                Rows
                <input type="number" min="1" max="100" bind:value={typedRows} class="w-20 rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-2 py-1.5 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none" />
            </label>
            <span class="pb-2 text-sm text-[var(--color-ink-muted)]">x</span>
            <label class="flex flex-col gap-0.5 text-xs text-[var(--color-ink-muted)]">
                Columns
                <input type="number" min="1" max="20" bind:value={typedColumns} class="w-20 rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-2 py-1.5 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none" />
            </label>
            <button type="submit" class="ml-auto rounded-md bg-[var(--color-accent)] px-3 py-1.5 text-sm font-semibold text-white hover:opacity-90">Insert</button>
        </form>
        <label class="flex items-center gap-2 text-sm text-[var(--color-ink-muted)]">
            <input type="checkbox" bind:checked={withHeader} class="rounded border-[var(--color-line)]" />
            Add a header row
        </label>
        <div class="w-full">
            <label for="table-caption" class="block text-xs text-[var(--color-ink-muted)] mb-1">Caption (optional)</label>
            <input
                id="table-caption"
                type="text"
                bind:value={caption}
                placeholder="Table caption"
                class="w-full rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-2 py-1.5 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none"
            />
        </div>
    </div>
</Modal>
