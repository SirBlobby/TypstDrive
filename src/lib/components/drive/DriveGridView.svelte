<script lang="ts">
    import DocCard from './DocCard.svelte';
    import DriveSectionTitle from './DriveSectionTitle.svelte';
    import FileCard from './FileCard.svelte';
    import FolderRow from './FolderRow.svelte';
    import ProjectFolderRow from './ProjectFolderRow.svelte';
    import type { DriveCategory } from '#lib/ts/drive/filters';
    import type { DuplicateKind } from '#lib/ts/drive/duplicates';
    import type { ItemSelection } from '#lib/ts/drive/selection.svelte';

    type ItemType = 'document' | 'folder' | 'file' | 'project';

    let {
        folders, projects, documents, files = [], readOnly = false, canShare = () => false, dragOverFolderId, setDragOverFolderId, activeMenu, setActiveMenu,
        navigateToFolder, handleDrop, openInfo, openRename, openDelete, shareItem, duplicate, changeFolderColor, replaceFile, openPreview, selectionFor
    }: {
        folders: any[];
        projects: any[];
        documents: any[];
        files?: any[];
        readOnly?: boolean;
        canShare?: (item: any) => boolean;
        dragOverFolderId: string | null;
        setDragOverFolderId: (id: string | null) => void;
        activeMenu: string | null;
        setActiveMenu: (id: string | null) => void;
        navigateToFolder: (folder: any) => void;
        handleDrop: (event: DragEvent, folderId: string | null) => void;
        openInfo: (item: any, type: string) => void;
        openRename: (id: string, name: string, type: ItemType) => void;
        openDelete: (id: string, type: ItemType, name: string) => void;
        shareItem: (item: any, kind?: 'document' | 'project' | 'folder') => void;
        duplicate: (id: string, kind: DuplicateKind) => void;
        changeFolderColor: (folder: any, color: string | null) => void;
        replaceFile: (file: any) => void;
        openPreview: (file: any) => void;
        selectionFor: (category: DriveCategory, item: any) => ItemSelection | undefined;
    } = $props();
</script>

{#if folders.length > 0 || projects.length > 0}
    <section class="mb-8">
        <DriveSectionTitle title="Folders & projects" />
        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 2xl:grid-cols-4 gap-3">
            {#each folders as folder (folder.id)}
                <FolderRow
                    {folder}
                    {dragOverFolderId}
                    {navigateToFolder}
                    {handleDrop}
                    deleteFolder={(id, name) => openDelete(id, 'folder', name)}
                    {setDragOverFolderId}
                    {activeMenu}
                    {setActiveMenu}
                    shareFolder={(target) => shareItem(target, 'folder')}
                    {openRename}
                    changeColor={changeFolderColor}
                    {openInfo}
                    {readOnly}
                    canShare={canShare(folder)}
                    selection={selectionFor('folder', folder)}
                />
            {/each}
            {#each projects as project (project.id)}
                <ProjectFolderRow
                    {project}
                    {activeMenu}
                    {setActiveMenu}
                    {openInfo}
                    {openRename}
                    deleteProject={(id, name) => openDelete(id, 'project', name)}
                    duplicateProject={(id) => duplicate(id, 'project')}
                    {shareItem}
                    {readOnly}
                    canShare={canShare(project)}
                    selection={selectionFor('project', project)}
                />
            {/each}
        </div>
    </section>
{/if}

{#if documents.length > 0 || files.length > 0}
    <section>
        <DriveSectionTitle title="Files" />
        <div class="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 xl:grid-cols-4 2xl:grid-cols-5 gap-4">
            {#each documents as doc}
                <DocCard
                    {doc}
                    {activeMenu}
                    {setActiveMenu}
                    {openInfo}
                    {openRename}
                    {shareItem}
                    deleteDoc={(id, name) => openDelete(id, 'document', name)}
                    duplicateDoc={(id) => duplicate(id, 'document')}
                    {readOnly}
                    canShare={canShare(doc)}
                    selection={selectionFor('document', doc)}
                />
            {/each}
            {#each files as file}
                <FileCard
                    {file}
                    deleteFile={(id, name) => openDelete(id, 'file', name)}
                    {openRename}
                    {openInfo}
                    onReplaced={replaceFile}
                    {openPreview}
                    {readOnly}
                    selection={selectionFor('file', file)}
                />
            {/each}
        </div>
    </section>
{/if}
