<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import TagChips from './tags/TagChips.svelte';
    import { tagPickerStore } from '#lib/ts/drive/tags';
    import { fileDataUrl } from '#lib/ts/drive/item-info';
    import ReplaceFileButton from './ReplaceFileButton.svelte';
    import SelectCheckbox from './SelectCheckbox.svelte';
    import type { ItemSelection } from '#lib/ts/drive/selection.svelte';

    let { file, deleteFile, openRename, openPreview, openInfo = undefined, onReplaced = undefined, readOnly = false, selection = undefined }: {
        file: any;
        readOnly?: boolean;
        deleteFile: (id: string, name: string) => void;
        openRename: (id: string, name: string, type: 'file') => void;
        openPreview: (file: any) => void;
        openInfo?: (file: any, type: string) => void;
        onReplaced?: (file: any) => void;
        selection?: ItemSelection;
    } = $props();

    const actionButtonClass = 'text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] p-1 rounded-md hover:bg-[var(--color-surface-sunken)]';

    let lowerName = $derived(file.name.toLowerCase());
    let isFont = $derived(lowerName.endsWith('.ttf') || lowerName.endsWith('.otf'));
    let isImage = $derived(file.mime_type.startsWith('image/'));
    let isPdf = $derived(file.mime_type === 'application/pdf' || lowerName.endsWith('.pdf'));
    let fileUrl = $derived(fileDataUrl(file));
    let previewFailed = $state(false);

    let shownDate = $derived(file.updated_at ?? file.created_at);
    let uploadedDate = $derived(
        new Date(shownDate ? (shownDate.endsWith('Z') ? shownDate : shownDate.replace(' ', 'T') + 'Z') : Date.now())
            .toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric' })
    );

    function handleOpen() {
        if (!isFont) {
            openPreview(file);
        }
    }
</script>

<div
    class="bg-[var(--color-surface)] rounded-lg shadow-sm border border-[var(--color-line)] flex flex-col transition relative group {isFont ? 'cursor-default' : 'hover:border-[var(--color-accent)] cursor-pointer'} {selection?.selected ? 'ring-2 ring-[var(--color-accent)] border-[var(--color-accent)]' : ''}"
    role="button"
    tabindex="0"
    data-drive-item
    onclick={(event) => { if (selection?.click(event)) return; handleOpen(); }}
    onkeydown={(e) => e.key === 'Enter' && handleOpen()}
    draggable="true"
    ondragstart={(e) => e.dataTransfer?.setData('text/plain', JSON.stringify({ type: 'file', id: file.id }))}
>
    {#if selection}
        <SelectCheckbox {selection} label={file.name} class="absolute top-2 right-2 z-10 bg-[var(--color-surface)] p-0.5 shadow-sm" />
    {/if}
    <div class="h-40 w-full bg-[var(--color-surface-muted)] rounded-t-lg overflow-hidden flex items-center justify-center border-b border-[var(--color-line)] pointer-events-none">
        {#if isImage && !previewFailed}
            <img
                src={fileUrl}
                alt={file.name}
                loading="lazy"
                draggable="false"
                onerror={() => (previewFailed = true)}
                class="w-full h-full object-cover transition-transform duration-300 group-hover:scale-110"
            />
        {:else if isFont}
            <div class="p-4 bg-green-50 dark:bg-green-500/10 text-green-600 dark:text-green-400 rounded-lg transition-transform duration-300 group-hover:scale-110">
                <Icon icon="mdi:format-font" class="text-4xl" />
            </div>
        {:else}
            <div class="p-4 bg-green-50 dark:bg-green-500/10 text-green-600 dark:text-green-400 rounded-lg transition-transform duration-300 group-hover:scale-110">
                <Icon icon={isPdf ? 'mdi:file-pdf-box' : isImage ? 'mdi:image-outline' : 'mdi:file-outline'} class="text-4xl" />
            </div>
        {/if}
    </div>

    <div class="p-4 flex flex-col flex-grow">
        <div class="flex items-start justify-between gap-2">
            <h3 class="text-lg font-semibold text-[var(--color-ink)] truncate pointer-events-none" title={file.name}>{file.name}</h3>
            <div class="flex items-center gap-0.5 flex-shrink-0 opacity-0 group-hover:opacity-100 group-focus-within:opacity-100 transition-opacity">
                {#if openInfo}
                    <button aria-label="File info" title="View info" onclick={(e) => { e.stopPropagation(); openInfo(file, 'file'); }} class={actionButtonClass}>
                        <Icon icon="mdi:information-outline" class="text-lg" />
                    </button>
                {/if}
                <button aria-label="Tags" title="Tags" onclick={(e) => { e.stopPropagation(); tagPickerStore.set({ kind: 'file', id: file.id, name: file.name }); }} class={actionButtonClass}>
                    <Icon icon="mdi:tag-multiple-outline" class="text-lg" />
                </button>
                {#if !readOnly && onReplaced}
                    <ReplaceFileButton {file} {onReplaced} buttonClass={actionButtonClass} iconClass="text-lg" />
                {/if}
                {#if !readOnly}
                <button
                    aria-label="Rename file"
                    title="Rename file"
                    onclick={(e) => { e.stopPropagation(); openRename(file.id, file.name, 'file'); }}
                    class="text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] p-1 rounded-md hover:bg-[var(--color-surface-sunken)]"
                >
                    <Icon icon="mdi:pencil-outline" class="text-lg" />
                </button>
                <button
                    aria-label="Delete file"
                    title="Delete file"
                    onclick={(e) => { e.stopPropagation(); deleteFile(file.id, file.name); }}
                    class="text-[var(--color-ink-muted)] hover:text-[var(--color-danger)] p-1 rounded-md hover:bg-[var(--color-danger)]/10"
                >
                    <Icon icon="mdi:trash-can-outline" class="text-lg" />
                </button>
                {/if}
            </div>
        </div>
        <div class="mt-2"><TagChips kind="file" id={file.id} /></div>
        <p class="text-xs text-[var(--color-ink-muted)] flex items-center gap-1 mt-2 pointer-events-none">
            <Icon icon={isFont ? 'mdi:format-font' : isImage ? 'mdi:image-outline' : 'mdi:clock-outline'} class="text-sm" />
            {file.updated_at ? 'Replaced' : 'Uploaded'} {uploadedDate}
        </p>
    </div>
</div>
