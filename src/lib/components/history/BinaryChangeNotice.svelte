<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { formatSize, type FileChange } from '#lib/ts/review/project-diff';

    let { change }: { change: FileChange } = $props();

    const descriptions = {
        added: 'This file was added.',
        removed: 'This file was removed.',
        modified: 'This file was replaced.',
        unchanged: 'This file did not change.'
    };
</script>

<div class="flex flex-col items-center gap-2 rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] px-6 py-10 text-center">
    <Icon icon="mdi:file-image-outline" class="text-4xl text-[var(--color-ink-muted)]" />
    <p class="text-sm font-medium text-[var(--color-ink)]">{descriptions[change.status]}</p>
    <p class="text-xs text-[var(--color-ink-muted)]">
        {#if change.before}Before: {formatSize(change.before.size)}{/if}
        {#if change.before && change.after} · {/if}
        {#if change.after}After: {formatSize(change.after.size)}{/if}
    </p>
</div>
