<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import type { Snippet } from 'svelte';
    import { latexEnabledStore } from '#lib/ts/preview/latex-policy';
    import { zipImportEnabledStore } from '#lib/ts/drive/zip-import-policy';

    type FolderCrumb = { id: string; name: string };

    let {
        title,
        folderPath,
        showActions,
        showPath = false,
        rootLabel = 'Home',
        rootIcon = 'mdi:home-outline',
        isImporting,
        dragOverBreadcrumbIndex,
        onNavigate,
        onDropOnCrumb,
        onDragOverCrumb,
        onNewDocument,
        onNewLatexDocument,
        onNewDrawing,
        onNewProject,
        onNewFromTemplate,
        onNewFolder,
        onUpload,
        onImport,
        onImportGit,
        onImportZip,
        controls = undefined
    }: {
        title: string;
        folderPath: FolderCrumb[];
        showActions: boolean;
        showPath?: boolean;
        rootLabel?: string;
        rootIcon?: string;
        isImporting: boolean;
        dragOverBreadcrumbIndex: number | null;
        onNavigate: (index: number) => void;
        onDropOnCrumb: (e: DragEvent, folderId: string | null) => void;
        onDragOverCrumb: (index: number | null) => void;
        onNewDocument: () => void;
        onNewLatexDocument: () => void;
        onNewDrawing: () => void;
        onNewProject: () => void;
        onNewFromTemplate: () => void;
        onNewFolder: () => void;
        onUpload: () => void;
        onImport: () => void;
        onImportGit: () => void;
        onImportZip: () => void;
        controls?: Snippet;
    } = $props();

    let showNewMenu = $state(false);

    const allSecondaryNewItems = [
        { label: 'LaTeX document', description: 'LaTeX compiled with Tectonic', icon: 'mdi:sigma', color: 'text-teal-500', action: () => onNewLatexDocument() },
        { label: 'Drawing', description: 'Excalidraw sketch to draw together', icon: 'mdi:draw', color: 'text-orange-500', action: () => onNewDrawing() },
        { label: 'Project', description: 'Multi-file workspace', icon: 'mdi:folder-star', color: 'text-indigo-500', action: () => onNewProject() },
        { label: 'From template', description: 'Start from a Typst Universe template', icon: 'mdi:view-grid-plus-outline', color: 'text-sky-500', action: () => onNewFromTemplate() },
        { label: 'Folder', description: 'Organize your files', icon: 'mdi:folder-plus', color: 'text-yellow-500', action: () => onNewFolder() },
        { label: 'Import', description: '.docx, .tex, .md, .html', icon: 'mdi:file-import', color: 'text-purple-500', action: () => onImport() },
        { label: 'From ZIP', description: 'Project from a .zip archive', icon: 'mdi:folder-zip-outline', color: 'text-amber-500', action: () => onImportZip() },
        { label: 'From Git', description: 'Project from a GitHub, GitLab or Git repository', icon: 'mdi:git', color: 'text-orange-500', action: () => onImportGit() }
    ];

    let secondaryNewItems = $derived(
        allSecondaryNewItems.filter((item) => ($latexEnabledStore || item.label !== 'LaTeX document') && ($zipImportEnabledStore || item.label !== 'From ZIP'))
    );

    function runNewItem(action: () => void) {
        showNewMenu = false;
        action();
    }

    function handleWindowClick(e: MouseEvent) {
        if (!(e.target as HTMLElement).closest('.new-menu-container')) {
            showNewMenu = false;
        }
    }
</script>

<svelte:window onclick={handleWindowClick} />

<header class="mb-6">
    {#if (showActions || showPath) && folderPath.length > 0}
        <nav class="flex items-center gap-1 text-xs text-[var(--color-ink-muted)] mb-2 flex-wrap" aria-label="Folder path">
            <button
                onclick={() => onNavigate(-1)}
                ondragover={(e) => { e.preventDefault(); onDragOverCrumb(-1); }}
                ondragleave={() => onDragOverCrumb(null)}
                ondrop={(e) => onDropOnCrumb(e, null)}
                class="flex items-center gap-1 px-1.5 py-0.5 rounded hover:text-[var(--color-ink)] transition-colors {dragOverBreadcrumbIndex === -1 ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : ''}"
            >
                <Icon icon={rootIcon} class="text-sm" />
                {rootLabel}
            </button>
            {#each folderPath as folder, index}
                <span class="opacity-50">/</span>
                <button
                    onclick={() => onNavigate(index)}
                    ondragover={(e) => { e.preventDefault(); onDragOverCrumb(index); }}
                    ondragleave={() => onDragOverCrumb(null)}
                    ondrop={(e) => onDropOnCrumb(e, folder.id)}
                    class="px-1.5 py-0.5 rounded truncate max-w-48 hover:text-[var(--color-ink)] transition-colors {dragOverBreadcrumbIndex === index ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : ''}"
                >
                    {folder.name}
                </button>
            {/each}
        </nav>
    {/if}

    <div class="flex flex-col gap-4 lg:flex-row lg:items-center lg:justify-between">
        <h1 class="min-w-0 text-2xl font-bold text-[var(--color-ink)] truncate">{title}</h1>

        <div class="flex items-center gap-2 flex-wrap min-h-9.5">
            {#if controls}
                {@render controls()}
            {/if}

            {#if controls && showActions}
                <div class="w-px h-6 bg-[var(--color-line)] mx-1"></div>
            {/if}

            {#if showActions}
                <button onclick={onUpload} class="flex items-center gap-1.5 px-3 py-2 rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] text-sm font-medium text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)] transition-colors">
                    <Icon icon="mdi:tray-arrow-up" class="text-lg" />
                    Upload
                </button>

                <div class="relative flex new-menu-container">
                    <button onclick={onNewDocument} class="flex items-center gap-1.5 pl-3 pr-2.5 py-2 rounded-l-lg bg-[var(--color-accent)] text-sm font-semibold text-white hover:opacity-90 transition">
                        <Icon icon="mdi:file-document-plus-outline" class="text-lg" />
                        New document
                    </button>
                    <button
                        onclick={() => (showNewMenu = !showNewMenu)}
                        aria-label="More create options"
                        aria-haspopup="menu"
                        aria-expanded={showNewMenu}
                        class="px-2 py-2 rounded-r-lg bg-[var(--color-accent)] text-white border-l border-white/25 hover:opacity-90 transition"
                    >
                        <Icon icon="mdi:chevron-down" class="text-lg" />
                    </button>

                    {#if showNewMenu}
                        <div role="menu" class="absolute right-0 top-full mt-1 w-60 bg-[var(--color-surface)] rounded-lg shadow-xl border border-[var(--color-line)] p-1 z-30">
                            {#each secondaryNewItems as item}
                                <button
                                    role="menuitem"
                                    onclick={() => runNewItem(item.action)}
                                    disabled={item.label === 'Import' && isImporting}
                                    class="w-full text-left px-3 py-2 rounded-md hover:bg-[var(--color-surface-sunken)] flex items-center gap-3 disabled:opacity-50"
                                >
                                    <Icon icon={item.label === 'Import' && isImporting ? 'mdi:loading' : item.icon} class="text-xl {item.color} {item.label === 'Import' && isImporting ? 'animate-spin' : ''}" />
                                    <span>
                                        <span class="block text-sm font-medium text-[var(--color-ink)]">{item.label}</span>
                                        <span class="block text-xs text-[var(--color-ink-muted)]">{item.description}</span>
                                    </span>
                                </button>
                            {/each}
                        </div>
                    {/if}
                </div>
            {/if}
        </div>
    </div>
</header>
