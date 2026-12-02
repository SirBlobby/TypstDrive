<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { defaultFolderColor, folderColorOptions } from '#lib/ts/drive/folder-colors';

    let { color, label = 'Folder color', defaultColor = defaultFolderColor, columnsClass = 'grid-cols-5', onchange }: {
        color: string | null | undefined;
        label?: string;
        defaultColor?: string;
        columnsClass?: string;
        onchange: (color: string | null) => void;
    } = $props();

    function choose(event: MouseEvent, value: string | null) {
        event.stopPropagation();
        if (value !== (color ?? null)) onchange(value);
    }
</script>

<div class="grid {columnsClass} gap-1.5" role="radiogroup" aria-label={label}>
    {#each folderColorOptions as option (option.label)}
        {@const selected = (color ?? null) === option.value}
        <button
            type="button"
            role="radio"
            aria-checked={selected}
            aria-label={option.label}
            title={option.label}
            onclick={(event) => choose(event, option.value)}
            class="flex h-6 w-6 items-center justify-center rounded-full transition-transform hover:scale-110 {selected ? 'ring-2 ring-[var(--color-ink)] ring-offset-2 ring-offset-[var(--color-surface)]' : ''}"
            style="background-color: {option.value ?? defaultColor};"
        >
            {#if selected}
                <Icon icon="mdi:check" class="text-sm text-white" />
            {/if}
        </button>
    {/each}
</div>
