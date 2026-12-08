<script lang="ts">
	import { brandingStore } from '#lib/ts/themes/branding';
	import { recordOpened } from '#lib/ts/drive/recent';
	import { onMount, untrack } from 'svelte';
	import { get } from 'svelte/store';
	import { confirmLeavingWithUnsavedEdits } from '#lib/ts/collab/sync-status';
	import { beforeNavigate } from '$app/navigation';
	import { page } from '$app/state';
	import Editor from '#lib/components/Editor.svelte';
	import Preview from '#lib/components/Preview.svelte';
	import ErrorBanner from '#lib/components/ErrorBanner.svelte';
	import DocFooter from '#lib/components/DocFooter.svelte';
	import { focusModeStore } from '#lib/ts/editor/writing-goals';
	import FileTree from '#lib/components/project/FileTree.svelte';
	import AssetPreview from '#lib/components/project/AssetPreview.svelte';
	import MarkdownPreview from '#lib/components/project/MarkdownPreview.svelte';
	import { commentMarkerFor, editorFileKind, isMarkdownPath } from '#lib/ts/editor/file-kind';
	import { resolveRelativePath } from '#lib/ts/editor/markdown-preview';
	import { projectFileUrl } from '#lib/ts/drive/file-preview';
	import ProjectToolbar from '#lib/components/project/ProjectToolbar.svelte';
	import PublishPackageModal from '#lib/components/PublishPackageModal.svelte';
	import ConfirmModal from '#lib/components/ConfirmModal.svelte';
	import type { Diagnostic, PagePoint } from '#lib/ts/preview/typst-api';
	import { locateError } from '#lib/ts/preview/error-location';
	import { cursorClickSync, revealOffset } from '#lib/ts/editor/preview-sync';
	import { setSearchQuery, SearchQuery, openSearchPanel } from '@codemirror/search';
	import EditorContextMenu from '#lib/components/editor/EditorContextMenu.svelte';
	import SlashCommandPalette from '#lib/components/editor/SlashCommandPalette.svelte';
	import SelectionFormatBar from '#lib/components/editor/SelectionFormatBar.svelte';
	import { slashSessionStore } from '#lib/ts/editor/slash/slash-session';
	import CommentHighlights from '#lib/components/comments/CommentHighlights.svelte';
	import CommentsPanel from '#lib/components/comments/CommentsPanel.svelte';
	import SuggestionHighlights from '#lib/components/suggestions/SuggestionHighlights.svelte';
	import { openThread, reviewExtensions } from '#lib/ts/review/extensions';
	import { suggestingModeStore, suggestionsStore } from '#lib/ts/review/suggestions';
	import { liveDraftStore } from '#lib/ts/review/suggestion-drafts';
	import { previewText } from '#lib/ts/review/suggestion-preview';
	import { remoteDraftsChangedStore, shareEditingMode } from '#lib/ts/review/live';
	import { endReviewSession, startReviewSession, switchReviewFile } from '#lib/ts/review/session';
	import { editorErrors, documentStatsStore, speakerNotesStore, fileTreeCollapsedStore, outlineVisibleStore, commentsSidebarOpen, editorViewStore, projectFileNamesStore } from '#lib/ts/store';
	import { layoutModeStore, previewVisibleStore, previewWindowStore, splitRatioStore } from '#lib/ts/preview/mode';
	import PreviewWindowHost from '#lib/components/editor/PreviewWindowHost.svelte';
	import SplitDivider from '#lib/components/editor/SplitDivider.svelte';
	import SourcePopupHeader from '#lib/components/editor/SourcePopupHeader.svelte';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import { isPlaceholder, placeholderPath, type ProjectFile } from '#lib/ts/drive/project-tree';
	import { setProject, openFile, getOpenFile, closeFile, renameOpenFile, getAllText, openFiles, cleanupProject, presenceSources, setActiveFile } from '#lib/ts/collab/yjs-project';
	import { createFollowController } from '#lib/ts/collab/follow';
	import { filePresenceStore } from '#lib/ts/collab/presence';
	import { userStore } from '#lib/ts/account/auth';
	import { useItemWorkspace } from '#lib/ts/account/workspace';
	import { LivePreview } from '#lib/ts/preview/live/live-preview.svelte';
	import { CODE_TEXT_MESSAGE, PreviewTyping, caretFollower, type PageGesture } from '#lib/ts/preview/live/preview-typing.svelte';
	import { hiddenSourceClass, sourcePopupClass } from '#lib/ts/preview/live/hidden-source';
	import { PageMarks, type MarkSource } from '#lib/ts/preview/live/page-marks.svelte';
	import PageObjectBar from '#lib/components/preview/PageObjectBar.svelte';
	import { startsImageCall } from '#lib/ts/editor/image-edit';
	import PageMarkTracker from '#lib/components/preview/PageMarkTracker.svelte';
	import { previewTypingKeys } from '#lib/ts/preview/live/typing-keys';
	import { LspSession } from '#lib/ts/editor/lsp/session.svelte';
	import EditorTabs from '#lib/components/project/EditorTabs.svelte';
	import { loadTabs, sameTabs, saveTabs, tabAfterClosing, tabsAfterOpening } from '#lib/ts/editor/tabs';
	import { editorSettingsStore } from '#lib/ts/editor/settings';
	import { loadLspPolicy, lspEnabledStore } from '#lib/ts/editor/lsp/policy';
	import type { FindOptions } from '#lib/ts/editor/find-in-files';
	import { forgetPosition, rememberPosition, restorePosition } from '#lib/ts/editor/positions';
	import SearchEverywhere from '#lib/components/project/SearchEverywhere.svelte';
	import { closePalette, paletteOpenStore, openFilePalette, openTextSearch } from '#lib/ts/editor/palette';
	import OutlineSidebar from '#lib/components/editor/OutlineSidebar.svelte';
	import { noteFileOpened } from '#lib/ts/editor/recent-files';

	const projectId = page.params.id as string;

	let projectName = $state('Project');
	let entrypoint = $state('main.typ');
	let role = $state('owner');
	let files = $state<ProjectFile[]>([]);

	$effect(() => {
		projectFileNamesStore.set(Object.fromEntries(files.map((file) => [file.id, file.path])));
	});
	let activeFileId = $state('');
	let previewFileId = $state('');
	let openTabs = $state<string[]>([]);
	let live = $state.raw<LivePreview | null>(null);
	let svgs = $derived(live?.svgs ?? []);
	let errors = $derived(live?.errors ?? []);
	let draftsActive = $state(false);
	let showPublish = $state(false);
	let ready = $state(false);

	const viewerId = $userStore?.id ?? null;

	let readOnly = $derived(role === 'viewer');
	let canEdit = $derived(role === 'owner' || role === 'editor');
	const editorExtensions = [reviewExtensions(), cursorClickSync(syncPreviewToCursor), caretFollower(followCaret), previewTypingKeys((view, direction, extend) => typing.moveVertically(view, direction, extend))];
	let jumpTo = $state<(PagePoint & { seq: number }) | null>(null);
	let pendingSelection = $state<{ path: string; offset: number; search?: FindOptions } | null>(null);
	let showPreview = $derived($previewVisibleStore || readOnly);
	let previewPoppedOut = $derived($previewWindowStore && !readOnly);
	let previewFile = $derived(files.find((f) => f.id === previewFileId));
	let assetBesidePreview = $derived(!!previewFile && (readOnly || $layoutModeStore === 'preview'));
	let editorWidthClass = $derived(
		assetBesidePreview
			? 'w-full min-w-0 md:w-0 md:flex-1 border-r border-[var(--color-line)]'
			: $layoutModeStore === 'split'
				? 'w-full min-w-0 md:w-0 md:flex-[var(--editor-grow)_1_0%]'
				: $layoutModeStore === 'preview'
					? 'hidden'
					: 'flex-1 min-w-0'
	);
	let activeEntry = $derived(activeFileId ? getOpenFile(activeFileId) : undefined);
	let activePath = $derived(files.find((f) => f.id === activeFileId)?.path ?? '');
	let markdownEntry = $derived(!previewFile && ready && activeEntry && isMarkdownPath(activePath) ? activeEntry : null);
	let typingInPreview = $derived($editorSettingsStore.typeInPreview && $layoutModeStore === 'preview' && canEdit && ready && !previewFile && !markdownEntry && entrypoint.endsWith('.typ'));
	let canOpenErrors = $derived(!readOnly && (typingInPreview || $layoutModeStore !== 'preview'));
	const typing = new PreviewTyping(
		() => live,
		() => {
			const view = get(editorViewStore);
			return view ? { view, path: activePath } : null;
		}
	);
	let codeVisible = $derived(!typingInPreview || typing.popup !== null);
	let editorContainerClass = $derived(
		typingInPreview ? (typing.popup ? sourcePopupClass : hiddenSourceClass) : `flex flex-col min-h-0 ${editorWidthClass}`
	);
	let lspSession = $state.raw<LspSession | null>(null);
	let lspTree = $derived(files.map((f) => (f.kind === 'text' ? `${f.id}:${f.path}` : `${f.id}:${f.path}:${f.updated_at ?? ''}`)).join('|'));

	$effect(() => {
		if (!ready || !canEdit || !entrypoint.endsWith('.typ') || !$lspEnabledStore || !codeVisible) return;
		void lspTree;
		const session = untrack(
			() =>
				new LspSession({
					path: `/api/projects/${projectId}/lsp`,
					files: () => openFiles().map((entry) => ({ path: entry.path, text: entry.text })),
					openPath: (path) => {
						const file = files.find((f) => f.path === path);
						if (file) selectFile(file);
					}
				})
		);
		lspSession = session;
		return () => {
			session.close();
			lspSession = null;
		};
	});

	function markdownImageUrl(href: string) {
		const path = resolveRelativePath(activePath, href);
		const file = path ? files.find((candidate) => candidate.path === path) : undefined;
		return file ? projectFileUrl(projectId, file) : null;
	}

	const pageMarks = new PageMarks(() => live);

	function markSources(): MarkSource[] {
		void files;
		return openFiles()
			.filter((entry) => entry.path.endsWith('.typ'))
			.map((entry) => ({ path: entry.path, fileId: entry.fileId, doc: entry.doc, text: entry.text, awareness: entry.provider.awareness }));
	}

	function followCaret(edited: boolean) {
		if (typingInPreview) typing.followCursor(edited);
	}

	function recompileAfterFileChange() {
		live?.refresh();
	}

	function updateDrafts() {
		if (!live || !canEdit) return;
		const drafts: Record<string, string> = {};
		if ($suggestingModeStore || $slashSessionStore?.trigger === 'typed') {
			for (const entry of openFiles()) {
				if (!entry.provider.synced) continue;
				const source = { doc: entry.doc, text: entry.text, awareness: entry.provider.awareness };
				const preview = previewText(source, entry.fileId, entry.fileId === activeFileId);
				if (preview !== entry.text.toString()) drafts[entry.path] = preview;
			}
		}
		draftsActive = Object.keys(drafts).length > 0;
		live.setDrafts(draftsActive ? drafts : null);
	}

	$effect(() => {
		const preview = untrack(() => new LivePreview({ kind: 'project', id: projectId }, viewerId));
		live = preview;
		return () => {
			preview.close();
			live = null;
		};
	});

	$effect(() => {
		if (!live) return;
		const path = activePath;
		$editorErrors = draftsActive ? [] : live.errors.filter((error) => !error.file || error.file === path);
		if (live.stats) $documentStatsStore = live.stats;
		$speakerNotesStore = live.notes;
	});

	$effect(() => {
		if (!typingInPreview) untrack(() => typing.reset());
	});

	$effect(() => {
		if (ready) shareEditingMode(readOnly ? 'viewing' : $suggestingModeStore ? 'suggesting' : 'editing');
	});

	$effect(() => {
		$suggestionsStore;
		$liveDraftStore;
		$remoteDraftsChangedStore;
		$slashSessionStore;
		$suggestingModeStore;
		void live;
		untrack(updateDrafts);
	});

	function connectTextFile(file: ProjectFile) {
		if (getOpenFile(file.id)) return;
		openFile(file.id, file.path).text.observe(updateDrafts);
	}

	async function loadFiles(): Promise<boolean> {
		const res = await fetch(`/api/projects/${projectId}/files`);
		if (!res.ok) return false;
		files = await res.json();

		for (const f of files) {
			if (f.kind === 'text' && !isPlaceholder(f.path)) connectTextFile(f);
		}

		if (!activeFileId) {
			const editable = new Set(files.filter((f) => f.kind === 'text' && !isPlaceholder(f.path)).map((f) => f.id));
			const saved = $editorSettingsStore.restoreTabs ? loadTabs(projectId) : null;
			openTabs = saved?.tabs.filter((id) => editable.has(id)) ?? [];
			const entry = files.find((f) => f.path === entrypoint) ?? files.find((f) => editable.has(f.id));
			activeFileId = saved && editable.has(saved.active) ? saved.active : (openTabs[0] ?? entry?.id ?? '');
		}
		return true;
	}

	async function syncPreviewToCursor(offset: number) {
		if (!$editorSettingsStore.previewSync || !live || typingInPreview || !activePath.endsWith('.typ')) return;
		await revealInPreview(activePath, offset);
	}

	function revealInFile(path: string, offset: number) {
		const file = files.find((f) => f.path === path);
		if (!file) return;
		pendingSelection = { path, offset };
		selectFile(file);
	}

	async function revealInPreview(path: string, offset: number) {
		if (!live) return;
		const [position] = await live.jump(path, offset);
		if (position) jumpTo = { ...position, seq: (jumpTo?.seq ?? 0) + 1 };
	}

	function jumpInActiveFile(offset: number) {
		const view = $editorViewStore;
		if (readOnly) revealInPreview(activePath, offset);
		else if (view) revealOffset(view, offset);
	}

	function revealInOpenFile(fileId: string, offset: number, search: FindOptions) {
		const file = files.find((f) => f.id === fileId);
		if (!file) return;
		if (readOnly) revealInPreview(file.path, offset);
		else pendingSelection = { path: file.path, offset, search };
		selectFile(file);
		closePalette();
	}

	async function syncCursorToPreview(point: PagePoint, gesture?: PageGesture) {
		if (!live || (!typingInPreview && !$editorSettingsStore.previewSync)) return;
		typing.imageSelected = false;
		const target = await live.click(point, typingInPreview ? 'nearest' : undefined);
		if (typingInPreview && !target) typing.focusEnd();
		if (target?.kind === 'page') jumpTo = { ...target, seq: (jumpTo?.seq ?? 0) + 1 };
		if (target?.kind !== 'source') return;
		if (typingInPreview && gesture && typing.applyGesture(target, gesture)) return;
		revealInFile(target.path, target.offset);
		if (!typingInPreview || target.editable) return;
		if (startsImageCall(openFiles().find((entry) => entry.path === target.path)?.text.toString() ?? '', target.offset)) typing.imageSelected = true;
		else typing.openPopup({ reason: 'code', message: CODE_TEXT_MESSAGE });
	}

	function locateInSource(error: Diagnostic) {
		if (draftsActive || !error.file) return null;
		const entry = openFiles().find((candidate) => candidate.path === error.file);
		return entry ? locateError(entry.text.toString(), error) : null;
	}

	function openError(error: Diagnostic) {
		if (error.file && error.from != null && locateInSource(error)) revealInFile(error.file, error.from);
		if (typingInPreview) typing.openPopup({ reason: 'error', message: error.message });
	}

	$effect(() => {
		const view = $editorViewStore;
		if (!view || !pendingSelection || pendingSelection.path !== activePath) return;
		if (view.state.doc.toString() !== activeEntry?.text.toString()) return;
		const { offset, search } = pendingSelection;
		pendingSelection = null;
		revealOffset(view, offset);
		if (search) {
			view.dispatch({ effects: setSearchQuery.of(new SearchQuery({ search: search.query, caseSensitive: search.matchCase, regexp: search.regex, wholeWord: search.wholeWord })) });
			openSearchPanel(view);
		}
	});

	function openLinkedComment() {
		const fileId = page.url.searchParams.get('file');
		const commentId = page.url.searchParams.get('comment');
		const linkedFile = fileId ? files.find((file) => file.id === fileId) : null;
		if (linkedFile) selectFile(linkedFile);
		if (commentId) openThread(commentId);
	}

	function selectFile(file: ProjectFile) {
		noteFileOpened(projectId, file.id);
		if (file.kind === 'text') {
			activeFileId = file.id;
			previewFileId = '';
		} else {
			previewFileId = file.id;
		}
	}

	async function createFile(path: string) {
		const res = await fetch(`/api/projects/${projectId}/files`, {
			method: 'POST',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ path, kind: 'text', content: '' })
		});
		if (res.ok) {
			const file = await res.json();
			files = [...files, file].sort((a, b) => a.path.localeCompare(b.path));
			connectTextFile(file);
			activeFileId = file.id;
			previewFileId = '';
		}
	}

	async function createFolder(path: string) {
		const res = await fetch(`/api/projects/${projectId}/files`, {
			method: 'POST',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ path: placeholderPath(path), kind: 'text', content: '' })
		});
		if (res.ok) {
			const file = await res.json();
			files = [...files, file].sort((a, b) => a.path.localeCompare(b.path));
		}
	}

	async function uploadFiles(fileList: FileList, folder = '') {
		const form = new FormData();
		if (folder) form.append('folder', folder);
		for (const f of fileList) form.append('file', f);
		const res = await fetch(`/api/projects/${projectId}/files/upload`, { method: 'POST', body: form });
		if (res.ok) {
			await loadFiles();
			recompileAfterFileChange();
		} else {
			alert(`Upload failed: ${(await res.text()) || res.statusText}`);
		}
	}

	function filesInFolder(folder: string) {
		return files.filter((f) => f.path.startsWith(`${folder}/`));
	}

	function relocateFile(fileId: string, path: string) {
		files = files.map((f) => (f.id === fileId ? { ...f, path } : f));
		renameOpenFile(fileId, path);
	}

	function forgetFiles(removed: ProjectFile[]) {
		const removedIds = new Set(removed.map((f) => f.id));
		for (const fileId of removedIds) {
			closeFile(fileId);
			forgetPosition(positionKey(fileId));
		}
		files = files.filter((f) => !removedIds.has(f.id));
		const nextTab = removedIds.has(activeFileId) ? tabAfterClosing(openTabs, activeFileId) : activeFileId;
		openTabs = openTabs.filter((id) => !removedIds.has(id));
		if (!files.some((f) => f.id === activeFileId)) {
			activeFileId = removedIds.has(nextTab) ? (openTabs[0] ?? '') : nextTab;
		}
	}

	function positionKey(fileId: string) {
		return `${projectId}:${fileId}`;
	}

	function closeTab(fileId: string) {
		if (fileId === activeFileId) activeFileId = tabAfterClosing(openTabs, fileId);
		openTabs = openTabs.filter((id) => id !== fileId);
	}

	function reorderTab(draggedId: string, targetId: string) {
		const from = openTabs.indexOf(draggedId);
		const to = openTabs.indexOf(targetId);
		if (from === -1 || to === -1) return;
		const next = [...openTabs];
		next.splice(from, 1);
		next.splice(from < to ? to - 1 : to, 0, draggedId);
		openTabs = next;
	}

	let tabFiles = $derived(openTabs.map((id) => files.find((f) => f.id === id)).filter((f): f is ProjectFile => !!f));

	$effect(() => {
		if (!activeFileId) return;
		const currentTabs = untrack(() => openTabs);
		const nextTabs = tabsAfterOpening(currentTabs, activeFileId, $editorSettingsStore);
		if (!sameTabs(currentTabs, nextTabs)) openTabs = nextTabs;
	});

	$effect(() => {
		if (ready) saveTabs(projectId, openTabs, activeFileId);
	});

	$effect(() => {
		const view = $editorViewStore;
		if (!view) return;
		untrack(() => {
			if (pendingSelection?.path === activePath) return;
			if (view.state.doc.toString() !== activeEntry?.text.toString()) return;
			const { anchor, head } = view.state.selection.main;
			if (anchor === 0 && head === 0) restorePosition(positionKey(activeFileId), view);
		});
	});

	async function applyEntrypoint(res: Response) {
		const result: { entrypoint: string } = await res.json();
		entrypoint = result.entrypoint;
		recompileAfterFileChange();
	}

	async function renameFile(file: ProjectFile, path: string) {
		const res = await fetch(`/api/projects/${projectId}/files/${file.id}`, {
			method: 'PATCH',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ path })
		});
		if (!res.ok) return;
		relocateFile(file.id, path);
		await applyEntrypoint(res);
	}

	async function renameFolder(oldFolder: string, newFolder: string) {
		const res = await fetch(`/api/projects/${projectId}/folders`, {
			method: 'PATCH',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ from: oldFolder, to: newFolder })
		});
		if (!res.ok) return;
		const prefix = `${oldFolder}/`;
		for (const file of filesInFolder(oldFolder)) relocateFile(file.id, `${newFolder}/${file.path.slice(prefix.length)}`);
		await applyEntrypoint(res);
	}

	let fileToDelete = $state<ProjectFile | null>(null);
	let folderToDelete = $state<string | null>(null);

	function deleteFile(file: ProjectFile) {
		fileToDelete = file;
	}

	function deleteFolder(folder: string) {
		folderToDelete = folder;
	}

	async function confirmDeleteFile() {
		const file = fileToDelete;
		fileToDelete = null;
		if (!file) return;
		const res = await fetch(`/api/projects/${projectId}/files/${file.id}`, { method: 'DELETE' });
		if (!res.ok) return;
		forgetFiles([file]);
		await applyEntrypoint(res);
	}

	async function confirmDeleteFolder() {
		const folder = folderToDelete;
		folderToDelete = null;
		if (!folder) return;
		const res = await fetch(`/api/projects/${projectId}/folders?path=${encodeURIComponent(folder)}`, { method: 'DELETE' });
		if (!res.ok) return;
		forgetFiles(filesInFolder(folder));
		await applyEntrypoint(res);
	}

	async function setEntry(file: ProjectFile) {
		const res = await fetch(`/api/projects/${projectId}/entrypoint`, {
			method: 'PUT',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ entrypoint: file.path })
		});
		if (res.ok) await applyEntrypoint(res);
	}

	$effect(() => {
		setActiveFile(activeFileId || null);
		switchReviewFile(activeFileId || null);
	});

	function followIntoFile(fileId: string) {
		if (!files.some((file) => file.id === fileId && file.kind === 'text')) return;
		activeFileId = fileId;
		previewFileId = '';
	}

	function startProjectReview() {
		startReviewSession({
			scope: 'project',
			scopeId: projectId,
			fileId: activeFileId || null,
			sourceFor: (fileId) => {
				const entry = fileId ? getOpenFile(fileId) : undefined;
				return entry ? { doc: entry.doc, text: entry.text, awareness: entry.provider.awareness } : null;
			},
			filePath: (fileId) => files.find((file) => file.id === fileId)?.path ?? 'Deleted file',
			openFile: followIntoFile
		});
	}

	beforeNavigate(confirmLeavingWithUnsavedEdits);

	onMount(() => {
		loadLspPolicy();
		setProject(projectId);
		recordOpened('project', projectId);
		startProjectReview();
		const stopFollowController = createFollowController({ sources: presenceSources, activeFileId: () => activeFileId, openFile: followIntoFile });

		function handleGlobalKey(event: KeyboardEvent) {
			const isMac = /Mac|iPhone|iPad/.test(navigator.platform);
			const commandKey = isMac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey;
			if (!commandKey || event.shiftKey || event.altKey || event.key.toLowerCase() !== 'p') return;
			event.preventDefault();
			event.stopPropagation();
			if (event.repeat) return;
			openFilePalette();
		}
		window.addEventListener('keydown', handleGlobalKey, { capture: true });

		fetch(`/api/projects/${projectId}`)
			.then((r) => r.json())
			.then((p) => {
				if (p && p.name) projectName = p.name;
				if (p && p.entrypoint) entrypoint = p.entrypoint;
				if (p && p.effective_role) role = p.effective_role;
				useItemWorkspace(`/project/${projectId}`, p, $userStore?.id);
				suggestingModeStore.set(role === 'suggester');
			})
			.then(loadFiles)
			.then(() => {
				ready = true;
				openLinkedComment();
			})
			.catch((e) => console.error('Failed to load project', e));

		function handleKeydown(event: KeyboardEvent) {
			const isMac = /Mac|iPhone|iPad/.test(navigator.platform);
			const key = event.key.toLowerCase();
			if ((key !== 'f' && key !== 'h') || !event.shiftKey || !(isMac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey)) return;
			event.preventDefault();
			event.stopPropagation();
			openTextSearch(key === 'h' && canEdit);
		}
		window.addEventListener('keydown', handleKeydown, { capture: true });

		return () => {
			window.removeEventListener('keydown', handleKeydown, { capture: true });
			window.removeEventListener('keydown', handleGlobalKey, { capture: true });
			stopFollowController();
			endReviewSession();
			cleanupProject();
			projectFileNamesStore.set({});
		};
	});
</script>

<svelte:head>
	<title>{projectName} - {$brandingStore.site_name}</title>
</svelte:head>

<div class="flex flex-col h-screen relative" class:focus-mode={$focusModeStore}>
	<div data-focus-hidden class="contents">
	<ProjectToolbar
		{projectName}
		{projectId}
		{entrypoint}
		{role}
		activeText={activeEntry?.text ?? null}
		{activePath}
		{getAllText}
		onPublish={() => (showPublish = true)}
		onFilesChanged={loadFiles}
		onFindInFiles={() => openTextSearch(false)}
		onReplaceInFiles={canEdit ? () => openTextSearch(true) : undefined}
	/>
	</div>

	<main class="flex-1 flex overflow-hidden relative" style="--editor-grow: {$splitRatioStore}; --preview-grow: {1 - $splitRatioStore}">
		{#if $fileTreeCollapsedStore}
			<aside data-focus-hidden class="w-10 flex-shrink-0 hidden md:flex flex-col items-center py-2 bg-[var(--color-surface)] border-r border-[var(--color-line)]">
				<button onclick={() => fileTreeCollapsedStore.set(false)} title="Show files" aria-label="Show files" class="p-1.5 rounded hover:bg-[var(--color-surface-sunken)] text-[var(--color-ink-muted)]">
					<Icon icon="mdi:file-tree-outline" class="text-lg" />
				</button>
			</aside>
		{:else}
			<aside data-focus-hidden class="w-56 flex-shrink-0 hidden md:flex flex-col h-full overflow-hidden">
				<div class="flex-1 min-h-0">
					<FileTree
						{files}
						activeFileId={previewFile?.id ?? activeFileId}
						{entrypoint}
						readOnly={!canEdit}
						presence={$filePresenceStore}
						onSelect={selectFile}
						onCreate={createFile}
						onCreateFolder={createFolder}
						onUpload={uploadFiles}
						onRename={renameFile}
						onDelete={deleteFile}
						onRenameFolder={renameFolder}
						onDeleteFolder={deleteFolder}
						onSetEntry={setEntry}
						onCollapse={() => fileTreeCollapsedStore.set(true)}
					/>
				</div>
			</aside>
		{/if}

		{#if $outlineVisibleStore}
			<div data-focus-hidden class="contents">
				<OutlineSidebar text={activeEntry?.text ?? null} filePath={previewFile?.path ?? activePath} onJump={jumpInActiveFile} />
			</div>
		{/if}

		{#if !readOnly || previewFile}
			<div class={editorContainerClass} data-focus-editor>
				{#if typingInPreview && typing.popup}
					<SourcePopupHeader popup={typing.popup} onClose={() => typing.closePopup()} />
				{/if}
				{#if !readOnly}
					<EditorTabs tabs={tabFiles} activeId={previewFile ? '' : activeFileId} onSelect={selectFile} onClose={closeTab} onReorder={reorderTab} />
				{/if}
				{#if previewFile}
					<AssetPreview {projectId} file={previewFile} onClose={() => (previewFileId = '')} />
				{:else if ready && activeEntry}
					{#key activeFileId}
						<Editor ytext={activeEntry.text} undoManager={activeEntry.undoManager} awarenessProvider={activeEntry.provider} filePath={activePath} lsp={lspSession} lspPath={activePath} extensions={[...editorExtensions, rememberPosition(positionKey(activeFileId))]} slash={{ insertDialogs: canEdit, embedDocuments: false, canComment: !readOnly }} />
						<CommentHighlights />
						<SuggestionHighlights />
					{/key}
				{:else if ready && !readOnly}
					<p class="flex flex-1 items-center justify-center p-6 text-sm text-[var(--color-ink-muted)]">Open a file from the file tree to edit it.</p>
				{/if}
			</div>
		{/if}

		{#if !readOnly && showPreview && $layoutModeStore === 'split'}
			<div data-focus-hidden class="contents">
				<SplitDivider />
			</div>
		{/if}

		{#if showPreview}
			<div class="{readOnly || $layoutModeStore === 'preview' ? 'flex-1' : 'w-full md:w-0 md:flex-[var(--preview-grow)_1_0%]'} min-w-0 relative bg-[var(--color-surface)] flex flex-col" data-focus-hidden>
				{#if markdownEntry}
					{#key activeFileId}
						<MarkdownPreview text={markdownEntry.text} path={activePath} resolveImage={markdownImageUrl} />
					{/key}
				{:else}
					<Preview
						{svgs}
						{jumpTo}
						caret={typingInPreview ? typing.caret : null}
						selection={typingInPreview ? typing.selection : []}
						marks={typingInPreview ? pageMarks.shown : []}
						onCommentClick={openThread}
						onPageDrag={typingInPreview ? (start, end) => typing.selectBetween(start, end) : undefined}
						caretWarning={errors.length > 0}
						onPageClick={syncCursorToPreview}
						onVisiblePages={(pages) => live?.setViewport(pages)}
					/>
					<ErrorBanner {errors} locate={locateInSource} onOpen={canOpenErrors ? openError : undefined} openWithoutLocation={typingInPreview} />
				{/if}
			</div>
		{/if}

		{#if previewPoppedOut}
			<PreviewWindowHost {svgs} {errors} {jumpTo} title={projectName} onPageClick={syncCursorToPreview} />
		{/if}

		{#if $commentsSidebarOpen}
			<div data-focus-hidden class="contents">
				<CommentsPanel canComment={!readOnly} canReview={canEdit} isOwner={role === 'owner'} onClose={() => ($commentsSidebarOpen = false)} />
			</div>
		{/if}
	</main>

	<DocFooter inProject goalKey={readOnly ? '' : `project:${projectId}`} />
</div>

{#if ready && !readOnly}
	<EditorContextMenu canComment={!readOnly} />
	<SlashCommandPalette />
	{#if typingInPreview}
		<PageMarkTracker marks={pageMarks} sources={markSources} />
	{/if}
	{#if typingInPreview && !typing.popup}
		<PageObjectBar {typing} />
		<SelectionFormatBar selection={typing.selection} insertDialogs={canEdit} embedDocuments={false} canComment={!readOnly} />
	{/if}
{/if}

{#if $paletteOpenStore}
	<SearchEverywhere
		{projectId}
		{files}
		{openTabs}
		commandConfig={activeEntry && !readOnly ? {
			fileKind: editorFileKind(activePath),
			context: { insertDialogs: canEdit, embedDocuments: false, canComment: !readOnly, commentMarker: commentMarkerFor(editorFileKind(activePath)) }
		} : null}
		onSelectFile={selectFile}
		textFiles={openFiles()}
		canReplace={canEdit}
		suggesting={$suggestingModeStore}
		onReveal={revealInOpenFile}
	/>
{/if}

{#if showPublish}
	<PublishPackageModal {projectId} onClose={() => (showPublish = false)} />
{/if}

{#if fileToDelete}
	<ConfirmModal
		title="Delete file"
		message={`'${fileToDelete.path}' will be permanently deleted from this project. This cannot be undone.`}
		confirmLabel="Delete"
		onconfirm={confirmDeleteFile}
		onclose={() => (fileToDelete = null)}
	/>
{/if}

{#if folderToDelete}
	<ConfirmModal
		title="Delete folder"
		message={`'${folderToDelete}' and the ${filesInFolder(folderToDelete).filter((f) => !isPlaceholder(f.path)).length} file(s) inside it will be permanently deleted from this project. This cannot be undone.`}
		confirmLabel="Delete"
		onconfirm={confirmDeleteFolder}
		onclose={() => (folderToDelete = null)}
	/>
{/if}
