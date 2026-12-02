<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import NewFileModal from './NewFileModal.svelte';
	import PromptModal from '../PromptModal.svelte';
	import FilePresence from './FilePresence.svelte';
	import type { AwarenessUser } from '#lib/ts/store';
	import { previewKindFor } from '#lib/ts/drive/file-preview';
	import { buildProjectTree, projectFolders, type ProjectFile, type TreeNode } from '#lib/ts/drive/project-tree';
	import { TOP_LEVEL, canMoveInto, movedPath, parentFolder, type DraggedItem } from '#lib/ts/drive/tree-moves';

	let {
		files = [],
		activeFileId = '',
		entrypoint = 'main.typ',
		readOnly = false,
		presence = new Map(),
		onSelect,
		onCreate,
		onCreateFolder,
		onUpload,
		onRename,
		onDelete,
		onRenameFolder,
		onDeleteFolder,
		onSetEntry,
		onCollapse
	}: {
		files?: ProjectFile[];
		activeFileId?: string;
		entrypoint?: string;
		readOnly?: boolean;
		presence?: Map<string, AwarenessUser[]>;
		onSelect: (file: ProjectFile) => void;
		onCreate: (path: string) => void;
		onCreateFolder: (path: string) => void;
		onUpload: (fileList: FileList, folder: string) => void;
		onRename: (file: ProjectFile, path: string) => void;
		onDelete: (file: ProjectFile) => void;
		onRenameFolder: (oldPath: string, newPath: string) => void;
		onDeleteFolder: (path: string) => void;
		onSetEntry: (file: ProjectFile) => void;
		onCollapse: () => void;
	} = $props();

	let fileInput: HTMLInputElement = $state()!;
	let newFileFolder = $state<string | null>(null);
	let newFolderParent = $state<string | null>(null);
	let fileToRename = $state<ProjectFile | null>(null);
	let folderToRename = $state<string | null>(null);
	let collapsedFolders = $state<Set<string>>(new Set());
	let dragged = $state.raw<DraggedItem | null>(null);
	let dropFolder = $state<string | null>(null);
	let selectedFolder = $state<string | null>(null);

	let tree = $derived(buildProjectTree(files));
	let folders = $derived(projectFolders(files));
	let defaultExtension = $derived(entrypoint.toLowerCase().endsWith('.tex') ? 'tex' : 'typ');
	let uploadFolder = $derived(selectedFolder !== null && folders.includes(selectedFolder) ? selectedFolder : TOP_LEVEL);

	function iconFor(file: ProjectFile): string {
		const lower = file.path.toLowerCase();
		if (lower.endsWith('.typ')) return 'mdi:alpha-t-box-outline';
		if (lower.endsWith('.tex')) return 'mdi:sigma';
		if (lower.endsWith('.toml')) return 'mdi:cog-outline';
		if (lower.endsWith('.bib')) return 'mdi:book-open-variant';
		if (lower.endsWith('.yml') || lower.endsWith('.yaml')) return 'mdi:code-braces';
		if (lower.endsWith('.md')) return 'mdi:language-markdown-outline';
		if (lower.endsWith('.txt')) return 'mdi:file-document-outline';
		const preview = previewKindFor(file.mime_type, file.path);
		if (preview === 'image') return 'mdi:image-outline';
		if (preview === 'pdf') return 'mdi:file-pdf-box';
		if (lower.endsWith('.ttf') || lower.endsWith('.otf')) return 'mdi:format-font';
		return 'mdi:file-outline';
	}

	function usersInFolder(path: string) {
		const users = new Map<string, AwarenessUser>();
		for (const file of files) {
			if (!file.path.startsWith(`${path}/`)) continue;
			for (const user of presence.get(file.id) ?? []) users.set(user.id ?? user.name, user);
		}
		return [...users.values()];
	}

	function toggleFolder(path: string) {
		selectedFolder = path;
		const next = new Set(collapsedFolders);
		if (next.has(path)) next.delete(path);
		else next.add(path);
		collapsedFolders = next;
	}

	function createFile(path: string) {
		newFileFolder = null;
		onCreate(path);
	}

	function createFolder(name: string) {
		const parent = newFolderParent;
		newFolderParent = null;
		const cleanName = cleanPath(name);
		if (!cleanName) return;
		const path = parent ? `${parent}/${cleanName}` : cleanName;
		if (folders.includes(path)) return;
		onCreateFolder(path);
	}

	function cleanPath(path: string) {
		return path.trim().replace(/^\/+|\/+$/g, '');
	}

	function renameFolder(path: string) {
		const oldPath = folderToRename;
		folderToRename = null;
		const newPath = cleanPath(path);
		if (!oldPath || !newPath || newPath === oldPath) return;
		if (newPath.startsWith(`${oldPath}/`) || folders.includes(newPath)) return;
		moveFolder(oldPath, newPath);
	}

	function moveFolder(oldPath: string, newPath: string) {
		if (selectedFolder === oldPath || selectedFolder?.startsWith(`${oldPath}/`)) {
			selectedFolder = newPath + selectedFolder.slice(oldPath.length);
		}
		onRenameFolder(oldPath, newPath);
	}

	function selectFile(file: ProjectFile) {
		selectedFolder = null;
		onSelect(file);
	}

	function renameFile(path: string) {
		const file = fileToRename;
		fileToRename = null;
		if (file && path !== file.path) onRename(file, path);
	}

	function canDropInto(folder: string) {
		return !readOnly && dragged !== null && canMoveInto(dragged, folder, files);
	}

	function startDrag(event: DragEvent, item: DraggedItem) {
		if (readOnly || !event.dataTransfer) return;
		dragged = item;
		event.dataTransfer.effectAllowed = 'move';
		event.dataTransfer.setData('text/plain', item.kind === 'file' ? item.file.path : item.path);
	}

	function endDrag() {
		dragged = null;
		dropFolder = null;
	}

	function isFileUpload(event: DragEvent) {
		return !readOnly && !dragged && !!event.dataTransfer?.types.includes('Files');
	}

	function dragOver(event: DragEvent, folder: string) {
		event.stopPropagation();
		const upload = isFileUpload(event);
		if (!upload && !canDropInto(folder)) {
			dropFolder = null;
			return;
		}
		event.preventDefault();
		if (event.dataTransfer) event.dataTransfer.dropEffect = upload ? 'copy' : 'move';
		dropFolder = folder;
	}

	function inDropZone(path: string) {
		if (!dropFolder) return false;
		return path === dropFolder || path.startsWith(`${dropFolder}/`);
	}

	function dragLeave(event: DragEvent) {
		const next = event.relatedTarget as Node | null;
		if (!next || !(event.currentTarget as Node).contains(next)) dropFolder = null;
	}

	function drop(event: DragEvent, folder: string) {
		event.preventDefault();
		event.stopPropagation();
		const item = dragged;
		endDrag();
		if (!item) {
			if (!readOnly && event.dataTransfer?.files.length) onUpload(event.dataTransfer.files, folder);
			return;
		}
		if (!canMoveInto(item, folder, files)) return;
		if (item.kind === 'file') onRename(item.file, movedPath(item, folder));
		else moveFolder(item.path, movedPath(item, folder));
	}
</script>

{#snippet headerButton(icon: string, title: string, onclick: () => void)}
	<button {onclick} {title} aria-label={title} class="p-1 rounded hover:bg-[var(--color-surface-sunken)] text-[var(--color-ink-muted)]">
		<Icon {icon} class="text-lg" />
	</button>
{/snippet}

{#snippet rowButton(icon: string, title: string, onclick: () => void, danger = false)}
	<button
		{onclick}
		{title}
		aria-label={title}
		class="p-0.5 rounded text-[var(--color-ink-muted)] {danger ? 'hover:bg-[var(--color-danger)]/10 hover:text-[var(--color-danger)]' : 'hover:bg-[var(--color-surface-sunken)]'}"
	>
		<Icon {icon} class="text-sm" />
	</button>
{/snippet}

{#snippet treeNodes(nodes: TreeNode[], depth: number)}
	{#each nodes as node (node.type === 'folder' ? `folder:${node.path}` : node.file.id)}
		{#if node.type === 'folder'}
			{@const collapsed = collapsedFolders.has(node.path)}
			<div
				role="treeitem"
				aria-expanded={!collapsed}
				aria-selected={uploadFolder === node.path}
				tabindex="-1"
				draggable={!readOnly}
				ondragstart={(event) => startDrag(event, { kind: 'folder', path: node.path })}
				ondragend={endDrag}
				ondragover={(event) => dragOver(event, node.path)}
				ondrop={(event) => drop(event, node.path)}
				class="group flex items-center gap-1 py-1.5 pr-2 text-sm {inDropZone(node.path)
					? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]'
					: uploadFolder === node.path
						? 'bg-[var(--color-surface-sunken)] text-[var(--color-ink)]'
						: 'text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-muted)]'} {dragged?.kind === 'folder' && dragged.path === node.path ? 'opacity-50' : ''}"
				style="padding-left: {0.5 + depth * 0.875}rem;"
			>
				<button class="flex items-center gap-1.5 flex-1 min-w-0 text-left" onclick={() => toggleFolder(node.path)} aria-expanded={!collapsed}>
					<Icon icon={collapsed ? 'mdi:chevron-right' : 'mdi:chevron-down'} class="text-sm flex-shrink-0" />
					<Icon icon={collapsed ? 'mdi:folder-outline' : 'mdi:folder-open-outline'} class="text-base flex-shrink-0 text-amber-500" />
					<span class="truncate">{node.name}</span>
					{#if collapsed && usersInFolder(node.path).length > 0}
						<FilePresence users={usersInFolder(node.path)} />
					{/if}
				</button>
				{#if !readOnly}
					<div class="flex items-center gap-0.5 opacity-0 group-hover:opacity-100 transition-opacity">
						{@render rowButton('mdi:file-plus-outline', `New file in ${node.name}`, () => (newFileFolder = node.path))}
						{@render rowButton('mdi:folder-plus-outline', `New folder in ${node.name}`, () => (newFolderParent = node.path))}
						{@render rowButton('mdi:pencil-outline', 'Rename folder', () => (folderToRename = node.path))}
						{@render rowButton('mdi:trash-can-outline', 'Delete folder', () => onDeleteFolder(node.path), true)}
					</div>
				{/if}
			</div>
			{#if !collapsed}
				{@render treeNodes(node.children, depth + 1)}
			{/if}
		{:else}
			{@const file = node.file}
			<div
				role="treeitem"
				aria-selected={activeFileId === file.id}
				tabindex="-1"
				draggable={!readOnly}
				ondragstart={(event) => startDrag(event, { kind: 'file', file })}
				ondragend={endDrag}
				ondragover={(event) => dragOver(event, parentFolder(file.path))}
				ondrop={(event) => drop(event, parentFolder(file.path))}
				class="group flex items-center gap-1 py-1.5 pr-2 text-sm cursor-pointer {activeFileId === file.id ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : inDropZone(file.path) ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : 'text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-muted)]'} {dragged?.kind === 'file' && dragged.file.id === file.id ? 'opacity-50' : ''}"
				style="padding-left: {0.5 + depth * 0.875 + (depth > 0 ? 0.875 : 0)}rem;"
			>
				<button class="flex items-center gap-2 flex-1 min-w-0 text-left" onclick={() => selectFile(file)} title={file.path}>
					<Icon icon={iconFor(file)} class="text-base flex-shrink-0" />
					<span class="truncate">{node.name}</span>
					{#if file.path === entrypoint}
						<span title="Entrypoint">
							<Icon icon="mdi:star" class="text-amber-500 text-xs flex-shrink-0" />
						</span>
					{/if}
					{#if presence.get(file.id)?.length}
						<FilePresence users={presence.get(file.id) ?? []} />
					{/if}
				</button>
				{#if !readOnly}
					<div class="flex items-center gap-0.5 opacity-0 group-hover:opacity-100 transition-opacity">
						{#if file.kind === 'text' && /\.(typ|tex)$/i.test(file.path) && file.path !== entrypoint}
							{@render rowButton('mdi:star-outline', 'Set as entrypoint', () => onSetEntry(file))}
						{/if}
						{@render rowButton('mdi:pencil-outline', 'Rename', () => (fileToRename = file))}
						{@render rowButton('mdi:trash-can-outline', 'Delete', () => onDelete(file), true)}
					</div>
				{/if}
			</div>
		{/if}
	{/each}
{/snippet}

<div class="h-full flex flex-col bg-[var(--color-surface)] border-r border-[var(--color-line)]">
	<div class="flex items-center justify-between px-3 py-2 border-b border-[var(--color-line)]">
		<span class="text-xs font-semibold uppercase tracking-wide text-[var(--color-ink-muted)]">Files</span>
		<div class="flex items-center gap-1">
			{#if !readOnly}
				{@render headerButton('mdi:file-plus-outline', 'New file', () => (newFileFolder = ''))}
				{@render headerButton('mdi:folder-plus-outline', 'New folder', () => (newFolderParent = ''))}
				{@render headerButton('mdi:upload', uploadFolder ? `Upload files or a .zip into ${uploadFolder}` : 'Upload files or a .zip', () => fileInput.click())}
				<input bind:this={fileInput} type="file" multiple class="hidden" onchange={(e) => { const t = e.target as HTMLInputElement; if (t.files) onUpload(t.files, uploadFolder); t.value = ''; }} />
			{/if}
			{@render headerButton('mdi:chevron-double-left', 'Collapse files', onCollapse)}
		</div>
	</div>

	<div
		role="tree"
		aria-label="Project files"
		tabindex="-1"
		class="flex-1 overflow-y-auto py-1"
		onclick={(event) => { if (event.target === event.currentTarget) selectedFolder = null; }}
		onkeydown={(event) => { if (event.key === 'Escape') selectedFolder = null; }}
		ondragover={(event) => dragOver(event, TOP_LEVEL)}
		ondragleave={dragLeave}
		ondrop={(event) => drop(event, TOP_LEVEL)}
	>
		{@render treeNodes(tree, 0)}
		{#if dragged && canMoveInto(dragged, TOP_LEVEL, files)}
			<div class="mx-2 my-1 flex h-8 items-center justify-center rounded border-2 border-dashed text-xs select-none {dropFolder === TOP_LEVEL ? 'border-[var(--color-accent)] bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : 'border-[var(--color-line)] text-[var(--color-ink-muted)]'}">
				Move to top level
			</div>
		{/if}
	</div>
</div>

{#if newFileFolder !== null}
	<NewFileModal
		existingPaths={files.map((file) => file.path)}
		{folders}
		initialFolder={newFileFolder}
		{defaultExtension}
		onsubmit={createFile}
		onclose={() => (newFileFolder = null)}
	/>
{/if}

{#if newFolderParent !== null}
	<PromptModal
		title={newFolderParent ? `New folder in ${newFolderParent}` : 'New folder'}
		label="Folder name"
		icon="ph:folder-plus"
		placeholder="chapters"
		confirmLabel="Create"
		onsubmit={createFolder}
		onclose={() => (newFolderParent = null)}
	/>
{/if}

{#if folderToRename}
	<PromptModal
		title="Rename folder"
		label="New path"
		icon="ph:pencil-simple"
		value={folderToRename}
		confirmLabel="Rename"
		onsubmit={renameFolder}
		onclose={() => (folderToRename = null)}
	/>
{/if}

{#if fileToRename}
	<PromptModal
		title="Rename file"
		label="New path"
		icon="ph:pencil-simple"
		value={fileToRename.path}
		selectFileName
		confirmLabel="Rename"
		onsubmit={renameFile}
		onclose={() => (fileToRename = null)}
	/>
{/if}
