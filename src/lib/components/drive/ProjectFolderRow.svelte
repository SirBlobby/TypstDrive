<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import TagChips from './tags/TagChips.svelte';
    import { tagPickerStore } from '#lib/ts/drive/tags';
    import { goto } from '$app/navigation';
    import { downloadProject } from '#lib/ts/drive/downloads';
    import StarButton from '#lib/components/drive/stars/StarButton.svelte';
    import SelectCheckbox from './SelectCheckbox.svelte';
    import ExportMenuItems from './ExportMenuItems.svelte';
    import type { ItemSelection } from '#lib/ts/drive/selection.svelte';

    let { project, activeMenu, setActiveMenu, openInfo, openRename, deleteProject, duplicateProject = undefined, shareItem = undefined, readOnly = false, canShare = false, selection = undefined }: {
        project: any;
        activeMenu: string | null;
        setActiveMenu: (id: string | null) => void;
        openInfo: (project: any, type: string) => void;
        openRename: (id: string, name: string, type: 'project') => void;
        deleteProject: (id: string, name: string) => void;
        duplicateProject?: (id: string) => void;
        shareItem?: (item: any, kind: 'project') => void;
        readOnly?: boolean;
        canShare?: boolean;
        selection?: ItemSelection;
    } = $props();

    let dropUp = $state(false);

    function openProject() {
        goto(`/project/${project.id}`);
    }

    function toggleMenu(e: MouseEvent) {
        e.stopPropagation();
        if (activeMenu === project.id) {
            setActiveMenu(null);
        } else {
            const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
            dropUp = window.innerHeight - rect.bottom < 420;
            setActiveMenu(project.id);
        }
    }

    function handleDragStart(e: DragEvent) {
        e.dataTransfer?.setData('text/plain', JSON.stringify({ type: 'project', id: project.id }));
    }
</script>

<div
    class="flex flex-row items-center p-3 bg-[var(--color-surface)] border border-[var(--color-line)] rounded-lg shadow-sm cursor-pointer group transition relative hover:border-[var(--color-accent)] {activeMenu === project.id ? 'z-30' : ''} {selection?.selected ? 'ring-2 ring-[var(--color-accent)] border-[var(--color-accent)]' : ''}"
    role="button"
    tabindex="0"
    data-drive-item
    draggable={!readOnly}
    ondragstart={handleDragStart}
    onclick={(event) => { if (selection?.click(event)) return; openProject(); }}
    onkeydown={(e) => e.key === 'Enter' && openProject()}
    title={project.name}
>
    {#if selection}
        <SelectCheckbox {selection} label={project.name} class="absolute -top-2 -left-2 z-10 bg-[var(--color-surface)] shadow-sm" />
    {/if}
    <div class="flex items-center justify-center w-10 h-10 bg-indigo-50 dark:bg-indigo-500/10 rounded-md group-hover:scale-105 transition-transform pointer-events-none shrink-0 mr-3">
        <Icon icon="mdi:folder-star" class="text-2xl text-indigo-500" />
    </div>
    <div class="min-w-0 w-full pointer-events-none pr-14">
        <p class="font-medium text-[var(--color-ink)] text-sm truncate">{project.name}</p>
        <TagChips kind="project" id={project.id} compact />
        <p class="text-xs text-[var(--color-ink-muted)] truncate">{readOnly && project.effective_role ? project.effective_role : 'Project'}</p>
    </div>

    <div class="absolute top-1/2 -translate-y-1/2 right-2 action-menu-container flex items-center">
        <StarButton kind="project" id={project.id} name={project.name} />
        <button aria-label="Project actions" onclick={toggleMenu} class="text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] opacity-0 group-hover:opacity-100 {activeMenu === project.id ? 'opacity-100' : ''} transition-opacity p-1 rounded hover:bg-[var(--color-surface-sunken)]">
            <Icon icon="mdi:dots-vertical" class="text-lg" />
        </button>

        {#if activeMenu === project.id}
            <div class="absolute right-0 {dropUp ? 'bottom-full mb-1' : 'top-full mt-1'} w-44 bg-[var(--color-surface)] rounded-md shadow-xl border border-[var(--color-line)] py-1 z-[100] max-h-[70vh] overflow-y-auto">
                <button onclick={(e) => { e.stopPropagation(); setActiveMenu(null); openProject(); }} class="w-full text-left px-4 py-2 text-sm text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)] flex items-center gap-2">
                    <Icon icon="mdi:open-in-new" class="text-lg text-green-500" />
                    Open
                </button>
                <button onclick={(e) => { e.stopPropagation(); openInfo(project, 'project'); }} class="w-full text-left px-4 py-2 text-sm text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)] flex items-center gap-2">
                    <Icon icon="mdi:information-outline" class="text-lg text-blue-500" />
                    View Info
                </button>
                <button onclick={(e) => { e.stopPropagation(); setActiveMenu(null); tagPickerStore.set({ kind: 'project', id: project.id, name: project.name }); }} class="w-full text-left px-4 py-2 text-sm text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)] flex items-center gap-2">
                    <Icon icon="mdi:tag-multiple-outline" class="text-lg text-pink-500" />
                    Tags
                </button>
                <button onclick={(e) => { e.stopPropagation(); setActiveMenu(null); downloadProject(project.id); }} class="w-full text-left px-4 py-2 text-sm text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)] flex items-center gap-2">
                    <Icon icon="mdi:download" class="text-lg text-teal-500" />
                    Download ZIP
                </button>
                <ExportMenuItems kind="project" id={project.id} name={project.name} onstart={() => setActiveMenu(null)} />
                {#if canShare && shareItem}
                    <div class="h-px bg-[var(--color-line)] my-1"></div>
                    <button onclick={(e) => { e.stopPropagation(); shareItem(project, 'project'); }} class="w-full text-left px-4 py-2 text-sm text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)] flex items-center gap-2">
                        <Icon icon="mdi:share-variant-outline" class="text-lg text-[var(--color-accent)]" />
                        Share
                    </button>
                {/if}
                {#if !readOnly}
                    <div class="h-px bg-[var(--color-line)] my-1"></div>
                    <button onclick={(e) => { e.stopPropagation(); openRename(project.id, project.name, 'project'); }} class="w-full text-left px-4 py-2 text-sm text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)] flex items-center gap-2">
                        <Icon icon="mdi:pencil-outline" class="text-lg text-yellow-500" />
                        Rename
                    </button>
                    {#if duplicateProject}
                        <button onclick={(e) => { e.stopPropagation(); duplicateProject(project.id); }} class="w-full text-left px-4 py-2 text-sm text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)] flex items-center gap-2">
                            <Icon icon="mdi:content-copy" class="text-lg text-indigo-500" />
                            Duplicate
                        </button>
                    {/if}
                    <div class="h-px bg-[var(--color-line)] my-1"></div>
                    <button onclick={(e) => { e.stopPropagation(); deleteProject(project.id, project.name); }} class="w-full text-left px-4 py-2 text-sm text-[var(--color-danger)] hover:bg-[var(--color-danger)]/10 flex items-center gap-2">
                        <Icon icon="mdi:trash-can-outline" class="text-lg" />
                        Delete
                    </button>
                {/if}
            </div>
        {/if}
    </div>
</div>
