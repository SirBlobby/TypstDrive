<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import type { FileChange, FileChangeStatus } from '#lib/ts/review/project-diff';

    let { changes, selectedPath, onSelect }: {
        changes: FileChange[];
        selectedPath: string | null;
        onSelect: (path: string) => void;
    } = $props();

    let showUnchanged = $state(false);

    let visibleChanges = $derived(changes.filter((change) => showUnchanged || change.status !== 'unchanged'));
    let unchangedCount = $derived(changes.filter((change) => change.status === 'unchanged').length);

    const statusIcons: Record<FileChangeStatus, string> = {
        added: 'mdi:plus-box-outline',
        removed: 'mdi:minus-box-outline',
        modified: 'mdi:pencil-box-outline',
        unchanged: 'mdi:checkbox-blank-outline'
    };

    const statusStyles: Record<FileChangeStatus, string> = {
        added: 'text-emerald-600 dark:text-emerald-400',
        removed: 'text-rose-600 dark:text-rose-400',
        modified: 'text-amber-600 dark:text-amber-400',
        unchanged: 'text-[var(--color-ink-muted)]'
    };
</script>

<div class="flex h-full flex-col">
    <div class="flex items-center justify-between gap-2 border-b border-[var(--color-line)] px-3 py-2">
        <h2 class="text-xs font-semibold uppercase tracking-wider text-[var(--color-ink-muted)]">Files</h2>
        {#if unchangedCount > 0}
            <label class="flex items-center gap-1.5 text-xs text-[var(--color-ink-muted)]">
                <input type="checkbox" bind:checked={showUnchanged} class="rounded border-[var(--color-line)]" />
                Unchanged ({unchangedCount})
            </label>
        {/if}
    </div>
    <div class="flex-1 overflow-y-auto p-1.5">
        {#each visibleChanges as change (change.path)}
            <button
                type="button"
                onclick={() => onSelect(change.path)}
                class="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-sm transition {selectedPath === change.path ? 'bg-[var(--color-accent-soft)] text-[var(--color-ink)]' : 'text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)]'}"
                title={change.path}
            >
                <Icon icon={statusIcons[change.status]} class="flex-shrink-0 text-base {statusStyles[change.status]}" />
                <span class="truncate">{change.path}</span>
            </button>
        {:else}
            <p class="px-2 py-6 text-center text-xs text-[var(--color-ink-muted)]">No files changed.</p>
        {/each}
    </div>
</div>
