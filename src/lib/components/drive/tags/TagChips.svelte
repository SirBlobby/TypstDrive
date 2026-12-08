<script lang="ts">
    import { itemKey, tagsByItem } from '#lib/ts/drive/tags';
    import type { DriveCategory } from '#lib/ts/drive/filters';

    let { kind, id, compact = false }: { kind: DriveCategory; id: string; compact?: boolean } = $props();

    let tags = $derived($tagsByItem.get(itemKey(kind, id)) ?? []);
</script>

{#if tags.length > 0}
    <span class="flex min-w-0 flex-wrap items-center gap-1 pointer-events-none">
        {#each tags as tag (tag.id)}
            <span
                class="inline-flex max-w-[8rem] items-center gap-1 truncate rounded-full border px-1.5 {compact ? 'py-0 text-[10px]' : 'py-0.5 text-[11px]'} font-medium"
                style="border-color: {tag.color}; color: {tag.color}; background: color-mix(in srgb, {tag.color} 12%, transparent);"
                title={tag.name}
            >
                {tag.name}
            </span>
        {/each}
    </span>
{/if}
