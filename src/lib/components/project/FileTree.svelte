<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import NewFileModal from './NewFileModal.svelte';
	import PromptModal from '../PromptModal.svelte';
	import FilePresence from './FilePresence.svelte';
	import type { AwarenessUser } from '#lib/ts/store';
	import { previewKindFor } from '#lib/ts/drive/file-preview';
	import { buildProjectTree, projectFolders, type ProjectFile, type TreeNode } from '#lib/ts/drive/project-tree';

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
		onUpload: (fileList: FileList) => void;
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

	let tree = $derived(buildProjectTree(files));
	let folders = $derived(projectFolders(files));
	let defaultExtension = $derived(entrypoint.toLowerCase().endsWith('.tex') ? 'tex' : 'typ');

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

	function renameFolder(name: string) {
		const oldPath = folderToRename;
		folderToRename = null;
		if (!oldPath) return;
		const cleanName = cleanPath(name);
		if (!cleanName) return;
		const parent = folderOf(oldPath);
		const newPath = parent ? `${parent}/${cleanName}` : cleanName;
		if (newPath === oldPath) return;
		if (newPath.startsWith(`${oldPath}/`) || folders.includes(newPath)) return;
		onRenameFolder(oldPath, newPath);
	}

	function renameFile(name: string) {
		const file = fileToRename;
		fileToRename = null;
		if (!file) return;
		const folder = folderOf(file.path);
		const newPath = folder ? `${folder}/${name}` : name;
		if (newPath !== file.path) onRename(file, newPath);
	}

	let dragging: { type: 'file'; file: ProjectFile } | { type: 'folder'; path: string } | null = $state(null);
	let dropTargetKey: string | null = $state(null);

	function folderOf(path: string): string {
		const idx = path.lastIndexOf('/');
		return idx === -1 ? '' : path.slice(0, idx);
	}

	function destFolder(key: string): string {
		if (key === 'root') return '';
		if (key.startsWith('folder:')) return key.slice(7);
		return folderOf(files.find(f => f.id === key.slice(5))?.path ?? '');
	}

	function canDropOn(key: string): boolean {
		if (!dragging || readOnly) return false;
		const dest = destFolder(key);
		if (dragging.type === 'file') return folderOf(dragging.file.path) !== dest;
		const fp = dragging.path;
		return dest !== fp && !dest.startsWith(fp + '/') && folderOf(fp) !== dest;
	}

	function doDrop(key: string) {
		if (!dragging || !canDropOn(key)) return;
		const dest = destFolder(key);
		if (dragging.type === 'file') {
			const name = dragging.file.path.split('/').at(-1)!;
			onRename(dragging.file, dest ? `${dest}/${name}` : name);
		} else {
			const name = dragging.path.split('/').at(-1)!;
			onRenameFolder(dragging.path, dest ? `${dest}/${name}` : name);
		}
	}

	function startDrag(event: DragEvent, item: typeof dragging) {
		dragging = item;
		event.dataTransfer!.effectAllowed = 'move';
	}

	function overTarget(event: DragEvent, key: string) {
		if (!canDropOn(key)) return;
		event.preventDefault();
		event.dataTransfer!.dropEffect = 'move';
		dropTargetKey = key;
	}

	function leaveTarget(event: DragEvent, key: string) {
		if (dropTargetKey !== key) return;
		if (event.currentTarget instanceof Element && event.relatedTarget instanceof Node && event.currentTarget.contains(event.relatedTarget)) return;
		dropTargetKey = null;
	}

	function dropOn(event: DragEvent, key: string) {
		event.preventDefault();
		doDrop(key);
		dropTargetKey = null;
		dragging = null;
	}

	function endDrag() {
		dragging = null;
		dropTargetKey = null;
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
			{@const fKey = `folder:${node.path}`}
			<div
				role="treeitem"
				aria-expanded={!collapsedFolders.has(node.path)}
				aria-selected={false}
				tabindex={-1}
				class="group flex items-center gap-1 py-1.5 pr-2 text-sm {dropTargetKey === fKey ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : 'text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-muted)]'} {dragging?.type === 'folder' && dragging.path === node.path ? 'opacity-50' : ''}"
				style="padding-left: {0.5 + depth * 0.875}rem;"
				draggable={!readOnly}
				ondragstart={(e) => startDrag(e, { type: 'folder', path: node.path })}
				ondragover={(e) => overTarget(e, fKey)}
				ondragleave={(e) => leaveTarget(e, fKey)}
				ondrop={(e) => dropOn(e, fKey)}
				ondragend={endDrag}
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
			{@const fKey = `file:${file.id}`}
			<div
				role="treeitem"
				aria-selected={activeFileId === file.id}
				tabindex={-1}
				class="group flex items-center gap-1 py-1.5 pr-2 text-sm cursor-pointer {activeFileId === file.id || dropTargetKey === fKey ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : 'text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-muted)]'} {dragging?.type === 'file' && dragging.file.id === file.id ? 'opacity-50' : ''}"
				style="padding-left: {0.5 + depth * 0.875 + (depth > 0 ? 0.875 : 0)}rem;"
				draggable={!readOnly}
				ondragstart={(e) => startDrag(e, { type: 'file', file })}
				ondragover={(e) => overTarget(e, fKey)}
				ondragleave={(e) => leaveTarget(e, fKey)}
				ondrop={(e) => dropOn(e, fKey)}
				ondragend={endDrag}
			>
				<button class="flex items-center gap-2 flex-1 min-w-0 text-left" onclick={() => onSelect(file)} title={file.path}>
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
				{@render headerButton('mdi:upload', 'Upload file', () => fileInput.click())}
				<input bind:this={fileInput} type="file" multiple class="hidden" onchange={(e) => { const t = e.target as HTMLInputElement; if (t.files) onUpload(t.files); t.value = ''; }} />
			{/if}
			{@render headerButton('mdi:chevron-double-left', 'Collapse files', onCollapse)}
		</div>
	</div>

	<div class="flex-1 overflow-y-auto py-1">
		{@render treeNodes(tree, 0)}
		{#if dragging && canDropOn('root')}
			<div
				role="region"
				aria-label="Move to root"
				class="mx-2 my-1 h-8 rounded border-2 border-dashed flex items-center justify-center text-xs select-none {dropTargetKey === 'root' ? 'border-[var(--color-accent)] bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : 'border-[var(--color-line)] text-[var(--color-ink-muted)]'}"
				ondragover={(e) => overTarget(e, 'root')}
				ondragleave={(e) => leaveTarget(e, 'root')}
				ondrop={(e) => dropOn(e, 'root')}
			>
				Move to root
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
		label="Folder name"
		icon="ph:pencil-simple"
		value={folderToRename.split('/').at(-1) ?? folderToRename}
		confirmLabel="Rename"
		onsubmit={renameFolder}
		onclose={() => (folderToRename = null)}
	/>
{/if}

{#if fileToRename}
	<PromptModal
		title="Rename file"
		label="File name"
		icon="ph:pencil-simple"
		value={fileToRename.path.split('/').at(-1) ?? fileToRename.path}
		confirmLabel="Rename"
		onsubmit={renameFile}
		onclose={() => (fileToRename = null)}
	/>
{/if}
