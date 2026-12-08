<script lang="ts">
	import { downloadProject } from '#lib/ts/drive/downloads';
	import { isMuted, setMuted } from '#lib/ts/account/notifications';
	import NotificationsBell from '#lib/components/notifications/NotificationsBell.svelte';
	import { saveProjectVersion } from '#lib/ts/review/project-versions';
	import { SAVE_STATUS_VISIBLE_MS, saveStatusIcons, saveStatusLabels, type SaveStatus } from '#lib/ts/review/save-status';
	import { duplicateItem, duplicatePath } from '#lib/ts/drive/duplicates';
	import { userStore } from '#lib/ts/account/auth';
	import { goto } from '$app/navigation';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import { redoEdit, undoEdit } from '#lib/ts/editor/undo';
	import { editorViewStore, commentsSidebarOpen, outlineVisibleStore } from '../../ts/store';
	import { suggestingModeStore } from '#lib/ts/review/suggestions';
	import { formatBeforeSave, formatDocument } from '#lib/ts/editor/format';
	import { editorSettingsStore } from '#lib/ts/editor/settings';
	import { focusModeStore } from '#lib/ts/editor/writing-goals';
	import { currentKeybind } from '#lib/ts/editor/keybinds/keybinds-store';
	import { editShortcuts, matchesKeybind, shortcutText } from '#lib/ts/editor/keybinds/key-format';
	import { buildPageActions, registerPageActions } from '#lib/ts/editor/slash/page-actions';
	import { latexImageFormat, projectImageLibrary, typstImageFormat } from '#lib/ts/editor/image-library';
	import InsertDialogs from '../editor/insert/InsertDialogs.svelte';
	import { untrack } from 'svelte';
	import EditingModeSwitch from '../editor/EditingModeSwitch.svelte';
	import { choosePreviewMode, previewModeOptions, previewModeStore, previewWindowOption, previewWindowStore } from '#lib/ts/preview/mode';
	import PreviewModeMenu from '../editor/PreviewModeMenu.svelte';
	import { deletionNotice, trashRetentionStore } from '#lib/ts/drive/trash';
	import HeaderIconButton from '../editor/header/HeaderIconButton.svelte';
	import HeaderTypstLinks from '../editor/header/HeaderTypstLinks.svelte';
	import HeaderExportMenu from '../editor/header/HeaderExportMenu.svelte';
	import MenuExportItems from '../editor/header/MenuExportItems.svelte';
	import { downloadBlob, exportWithPandoc, printPdf } from '#lib/ts/preview/file-exports';
	import { applyPageSettings, readPageSettings } from '#lib/ts/editor/page-settings';
	import { exportProject, type ExportFormat } from '#lib/ts/preview/typst-api';
	import PageSettingsModal from '../PageSettingsModal.svelte';
	import PresentationMode from '../PresentationMode.svelte';
	import PresentMenu from '../presentation/PresentMenu.svelte';
	import type { PresentationLayout } from '#lib/ts/preview/presentation-sync';
	import Modal from '../Modal.svelte';
	import InfoModal from '../drive/InfoModal.svelte';
	import CollaboratorAvatars from '../editor/CollaboratorAvatars.svelte';
	import PromptModal from '../PromptModal.svelte';
	import ConfirmModal from '../ConfirmModal.svelte';
	import ShareModal from '../ShareModal.svelte';
	import CitationsModal from '../citations/CitationsModal.svelte';
	import GitModal from '../git/GitModal.svelte';
	import LatexFormattingBar from '../editor/LatexFormattingBar.svelte';
	import MarkdownFormattingBar from '../editor/MarkdownFormattingBar.svelte';
	import PlainFileBar from '../editor/PlainFileBar.svelte';
	import ProjectFormattingBar from './ProjectFormattingBar.svelte';
	import { editorFileKind } from '#lib/ts/editor/file-kind';

	let {
		projectName = 'Project',
		projectId,
		entrypoint = 'main.typ',
		role = 'owner',
		activeText = null,
		activePath = '',
		getAllText,
		onPublish,
		onFilesChanged,
		onFindInFiles,
		onReplaceInFiles
	}: {
		projectName?: string;
		projectId: string;
		entrypoint?: string;
		role?: string;
		activeText?: any;
		activePath?: string;
		getAllText: () => Record<string, string>;
		onPublish: () => void;
		onFilesChanged: () => void;
		onFindInFiles?: () => void;
		onReplaceInFiles?: () => void;
	} = $props();

	let isViewer = $derived(role === 'viewer');
	let canEdit = $derived(role === 'owner' || role === 'editor');
	let isOwner = $derived(role === 'owner');
	let directEditing = $derived(canEdit && !$suggestingModeStore);
	const isMac = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.platform);
	let imageLibrary = $derived(projectImageLibrary(projectId, onFilesChanged));
	let isLatexFile = $derived(activePath.toLowerCase().endsWith('.tex'));
	let isTypstFile = $derived(activePath.toLowerCase().endsWith('.typ'));
	let activeFileKind = $derived(activePath ? editorFileKind(activePath) : 'typst');
	const plainFileLabels: Record<string, string> = { bibtex: 'Bibliography', yaml: 'YAML', toml: 'TOML', plain: 'Text' };
	let isLatexProject = $derived(entrypoint.toLowerCase().endsWith('.tex'));
	let canPublish = $derived(isOwner && !isLatexProject);

	async function uploadProjectImage(file: File) {
		const form = new FormData();
		form.append('file', file);
		const response = await fetch(`/api/projects/${projectId}/files/upload`, { method: 'POST', body: form });
		if (!response.ok) throw new Error(await response.text());
		onFilesChanged();
		return file.name;
	}

	let isPageSettingsOpen = $state(false);
	let presentationLayout = $state<PresentationLayout | null>(null);
	let activeMenu = $state<string | null>(null);
	let showInfoModal = $state(false);
	let showRenameModal = $state(false);
	let showDeleteModal = $state(false);
	let showShareModal = $state(false);
	let showCitations = $state(false);
	let showGit = $state(false);
	let renameName = $state('');

	$effect(() => { renameName = projectName; });

	function safeName() {
		return projectName.replace(/[^a-z0-9_-]/gi, '_');
	}

	function handleExport(format: ExportFormat | 'typ') {
		if (format === 'typ') {
			const fileName = `${(activePath || 'main').replace(/\.[^.]+$/, '')}.${isLatexFile ? 'tex' : 'typ'}`;
			downloadBlob(new Blob([activeText ? activeText.toString() : ''], { type: 'text/plain;charset=utf-8' }), fileName);
			return;
		}
		exportProject(projectId, getAllText(), format, safeName()).catch((e) => {
			console.error(`Export to ${format} failed:`, e);
			alert(`Failed to export as ${format.toUpperCase()}`);
		});
	}

	function handlePrint() {
		printPdf({ project_id: projectId, files: getAllText() });
	}

	function handlePandocExport(format: string) {
		const content = getAllText()[entrypoint] ?? (activeText ? activeText.toString() : '');
		exportWithPandoc(format, { text: content, project_id: projectId }, safeName());
	}

	function handlePageSettings(settings: Record<string, string>, docSettings: Record<string, string>) {
		if (activeText) applyPageSettings(activeText, settings, docSettings);
	}

	function submitRename(name: string) {
		if (name && name !== projectName) {
			fetch(`/api/projects/${projectId}`, {
				method: 'PATCH',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({ name })
			}).then((res) => { if (res.ok) window.location.reload(); });
		}
		showRenameModal = false;
	}

	async function makeCopy() {
		try {
			const copyId = await duplicateItem('project', projectId);
			window.location.assign(duplicatePath('project', copyId));
		} catch (err) {
			alert((err as Error).message);
		}
	}

	function confirmDelete() {
		fetch(`/api/projects/${projectId}`, { method: 'DELETE' }).then((res) => {
			if (res.ok) goto('/drive');
		});
	}

	$effect(() => {
		const actions = buildPageActions({
			sourceLabel: `Active .${isLatexFile ? 'tex' : 'typ'} file`,
			canEdit,
			isLatex: isLatexProject,
			exportAs: (format) => handleExport(format === 'source' ? 'typ' : format),
			exportConverted: handlePandocExport,
			print: handlePrint,
			openShare: canEdit ? () => (showShareModal = true) : undefined,
			openPresentation: isViewer ? undefined : () => (presentationLayout = 'audience'),
			openSpeakerView: isViewer ? undefined : () => (presentationLayout = 'speaker'),
			openPageSettings: directEditing && !isLatexFile ? () => (isPageSettingsOpen = true) : undefined,
			openCitations: canEdit ? () => (showCitations = true) : undefined,
			openInfo: () => (showInfoModal = true),
			openFindInFiles: onFindInFiles,
			openReplaceInFiles: onReplaceInFiles,
			openGit: canEdit && $userStore ? () => (showGit = true) : undefined,
			makeCopy: $userStore ? makeCopy : undefined,
			rename: isOwner ? () => { renameName = projectName; showRenameModal = true; } : undefined,
			downloadArchive: () => downloadProject(projectId),
			openHistory: canEdit ? openHistory : undefined,
			saveVersion: canEdit ? handleSaveVersion : undefined
		});
		return untrack(() => registerPageActions(actions));
	});

	function handleWindowClick(e: MouseEvent) {
		const target = e.target as HTMLElement;
		if (!target.closest('.action-menu-container')) activeMenu = null;
	}

	let saveStatus = $state<SaveStatus>('idle');
	let saveStatusTimer: ReturnType<typeof setTimeout> | undefined;
	$effect(() => () => clearTimeout(saveStatusTimer));

	async function handleSaveVersion() {
		if (!canEdit || saveStatus === 'saving') return;
		saveStatus = 'saving';
		await formatBeforeSave($editorViewStore);
		try {
			const result = await saveProjectVersion(projectId);
			saveStatus = result.created ? 'saved' : 'unchanged';
		} catch (err) {
			console.error(err);
			saveStatus = 'error';
		}
		clearTimeout(saveStatusTimer);
		saveStatusTimer = setTimeout(() => (saveStatus = 'idle'), SAVE_STATUS_VISIBLE_MS);
	}

	function openHistory() {
		goto(`/project/${projectId}/history`);
	}

	function handleShortcut(event: KeyboardEvent) {
		if (!matchesKeybind(currentKeybind('saveVersion'), event)) return;
		event.preventDefault();
		handleSaveVersion();
	}

	function handleUndo() { activeMenu = null; if ($editorViewStore) undoEdit($editorViewStore); }
	function handleRedo() { activeMenu = null; if ($editorViewStore) redoEdit($editorViewStore); }

	let muted = $state(false);

	$effect(() => {
		const itemId = projectId;
		if (itemId) isMuted('project', itemId).then((value) => (muted = value));
	});

	async function toggleMuted() {
		activeMenu = null;
		const itemId = projectId;
		if (!itemId) return;
		try {
			await setMuted('project', itemId, !muted);
			muted = !muted;
		} catch (error) {
			alert((error as Error).message);
		}
	}
</script>

<svelte:window onclick={handleWindowClick} onkeydown={handleShortcut} />

<header class="flex flex-col border-b border-[var(--theme-border)] bg-[var(--theme-bg)] text-[var(--theme-text)] select-none w-full relative z-[70]">
	<div class="flex items-center justify-between px-4 py-2.5">
		<div class="flex items-center gap-3">
			<button onclick={() => goto('/drive')} class="p-1.5 text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] rounded-md hover:bg-[var(--color-surface-sunken)] transition-colors" title="Back to Drive">
				<Icon icon="mdi:arrow-left" class="text-xl" />
			</button>

			<div class="flex flex-col gap-0.5">
				<div class="flex items-center gap-2">
					<Icon icon="mdi:folder-multiple-outline" class="text-blue-500 text-base" />
					<h1 class="text-[16px] font-semibold text-[var(--color-ink)] tracking-tight truncate max-w-[200px] md:max-w-xs" title={projectName}>{projectName}</h1>
					{#if saveStatus !== 'idle'}
						<span class="flex items-center gap-1 text-xs {saveStatus === 'error' ? 'text-[var(--color-danger)]' : 'text-[var(--color-ink-muted)]'}">
							<Icon icon={saveStatusIcons[saveStatus]} class="text-sm {saveStatus === 'saving' ? 'animate-spin' : ''}" />
							{saveStatusLabels[saveStatus]}
						</span>
					{/if}
				</div>

				<div class="flex items-center gap-0.5 text-[13px] font-medium text-[var(--color-ink-muted)] -ml-1 action-menu-container">
					<div class="relative">
						<button onclick={(e) => { e.stopPropagation(); activeMenu = activeMenu === 'file' ? null : 'file'; }} class="px-2 py-0.5 rounded transition-colors {activeMenu === 'file' ? 'bg-[var(--theme-border)]' : 'hover:bg-[var(--theme-border)]'}">File</button>
						{#if activeMenu === 'file'}
							<div class="absolute left-0 top-full mt-1 w-64 bg-[var(--theme-bg)] rounded-xl shadow-xl border border-[var(--theme-border)] py-1 z-[100] max-h-[calc(100vh-8rem)] overflow-y-auto">
								<button onclick={() => { activeMenu = null; goto('/drive'); }} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)]">Back to Drive</button>
								{#if onFindInFiles}
									<button onclick={() => { activeMenu = null; onFindInFiles?.(); }} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)] flex items-center justify-between gap-2"><span class="flex items-center gap-2"><Icon icon="mdi:file-search-outline" class="text-base" /> Find in Files</span><span class="text-xs opacity-60">{isMac ? 'Cmd+Shift+F' : 'Ctrl+Shift+F'}</span></button>
								{/if}
								{#if onReplaceInFiles}
									<button onclick={() => { activeMenu = null; onReplaceInFiles?.(); }} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)] flex items-center justify-between gap-2"><span class="flex items-center gap-2"><Icon icon="mdi:find-replace" class="text-base" /> Replace in Files</span><span class="text-xs opacity-60">{isMac ? 'Cmd+Shift+H' : 'Ctrl+Shift+H'}</span></button>
								{/if}
								<button onclick={() => { activeMenu = null; showInfoModal = true; }} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)]">Project Info</button>
								<button onclick={() => { activeMenu = null; downloadProject(projectId); }} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)]">Download Project (.zip)</button>
								{#if $userStore}
									<button onclick={() => { activeMenu = null; makeCopy(); }} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)]">Make a Copy</button>
								{/if}
								{#if canEdit}
									<button onclick={() => { activeMenu = null; showShareModal = true; }} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)]">Share</button>
								{/if}
								{#if canEdit && $userStore}
									<button onclick={() => { activeMenu = null; showGit = true; }} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)] flex items-center gap-2"><Icon icon="mdi:git" class="text-base" /> Git Sync</button>
								{/if}
								{#if canEdit}
									<div class="h-px bg-[var(--theme-border)] my-1"></div>
									<button onclick={() => { activeMenu = null; handleSaveVersion(); }} disabled={saveStatus === 'saving'} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)] flex items-center justify-between">Save Version <span class="text-xs opacity-60">{shortcutText(currentKeybind('saveVersion'))}</span></button>
									<button onclick={() => { activeMenu = null; openHistory(); }} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)] flex items-center gap-2"><Icon icon="mdi:history" class="text-base" /> Version History</button>
									<button onclick={toggleMuted} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)] flex items-center justify-between gap-4 whitespace-nowrap">Mute notifications<Icon icon="mdi:check" class="text-sm {muted ? '' : 'invisible'}" /></button>
									<div class="h-px bg-[var(--theme-border)] my-1"></div>
									{#if isOwner}
										<button onclick={() => { activeMenu = null; renameName = projectName; showRenameModal = true; }} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)]">Rename</button>
									{/if}
									{#if !isLatexFile}
										<button onclick={() => { activeMenu = null; isPageSettingsOpen = true; }} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)]">Page Settings</button>
									{/if}
									{#if canPublish}
										<button onclick={() => { activeMenu = null; onPublish(); }} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)]">Publish as Package</button>
									{/if}
								{/if}
								<MenuExportItems
									sourceLabel={`active .${isLatexFile ? 'tex' : 'typ'}`}
									onPrint={() => { activeMenu = null; handlePrint(); }}
									onExport={(format) => { activeMenu = null; handleExport(format === 'source' ? 'typ' : format); }}
									onConvert={(format) => { activeMenu = null; handlePandocExport(format); }}
								/>
								{#if isOwner}
									<div class="h-px bg-[var(--theme-border)] my-1"></div>
									<button onclick={() => { activeMenu = null; showDeleteModal = true; }} class="w-full text-left px-4 py-1.5 text-sm text-[var(--color-danger)] hover:bg-[var(--color-danger)]/10">Delete Project</button>
								{/if}
							</div>
						{/if}
					</div>

					{#if canEdit}
						<div class="relative">
							<button onclick={(e) => { e.stopPropagation(); activeMenu = activeMenu === 'edit' ? null : 'edit'; }} class="px-2 py-0.5 rounded transition-colors {activeMenu === 'edit' ? 'bg-[var(--theme-border)]' : 'hover:bg-[var(--theme-border)]'}">Edit</button>
							{#if activeMenu === 'edit'}
								<div class="absolute left-0 top-full mt-1 min-w-48 w-max bg-[var(--theme-bg)] rounded-xl shadow-xl border border-[var(--theme-border)] py-1 z-[100]">
									<button onclick={handleUndo} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)] flex items-center justify-between gap-4 whitespace-nowrap">Undo <span class="text-xs opacity-60">{shortcutText(editShortcuts.undo)}</span></button>
									<button onclick={handleRedo} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)] flex items-center justify-between gap-4 whitespace-nowrap">Redo <span class="text-xs opacity-60">{shortcutText(editShortcuts.redo)}</span></button>
									<div class="h-px bg-[var(--theme-border)] my-1"></div>
									<button onclick={() => { activeMenu = null; showCitations = true; }} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)] flex items-center gap-2"><Icon icon="ph:quotes" class="text-base" /> Citations</button>
									{#if directEditing && isTypstFile}
										<button onclick={() => { activeMenu = null; if ($editorViewStore) formatDocument($editorViewStore); }} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)] flex items-center justify-between gap-4 whitespace-nowrap">Format document <span class="text-xs opacity-60">{shortcutText(currentKeybind('formatDocument'))}</span></button>
									{/if}
								</div>
							{/if}
						</div>
					{/if}

					<div class="relative">
						<button onclick={(e) => { e.stopPropagation(); activeMenu = activeMenu === 'view' ? null : 'view'; }} class="px-2 py-0.5 rounded transition-colors {activeMenu === 'view' ? 'bg-[var(--theme-border)]' : 'hover:bg-[var(--theme-border)]'}">View</button>
						{#if activeMenu === 'view'}
							<div class="absolute left-0 top-full mt-1 min-w-48 w-max bg-[var(--theme-bg)] rounded-xl shadow-xl border border-[var(--theme-border)] py-1 z-[100]">
								<button onclick={() => { activeMenu = null; $outlineVisibleStore = !$outlineVisibleStore; }} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)] flex items-center justify-between whitespace-nowrap gap-4">Outline<Icon icon="mdi:check" class="text-sm {$outlineVisibleStore ? '' : 'invisible'}" /></button>
								{#if $editorSettingsStore.writingGoals}
									<button onclick={() => { activeMenu = null; focusModeStore.update((focused) => !focused); }} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)] flex items-center justify-between whitespace-nowrap gap-4">Focus mode <span class="text-xs opacity-60">{shortcutText(currentKeybind('focusMode'))}</span></button>
								{/if}
								<div class="h-px bg-[var(--theme-border)] my-1"></div>
								{#each previewModeOptions as option (option.value)}
									<button onclick={() => { activeMenu = null; choosePreviewMode(option.value); }} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)] flex items-center justify-between whitespace-nowrap gap-4">{option.label}<Icon icon="mdi:check" class="text-sm {!$previewWindowStore && $previewModeStore === option.value ? '' : 'invisible'}" /></button>
								{/each}
								{#if !isViewer}
									<div class="h-px bg-[var(--theme-border)] my-1"></div>
									<button onclick={() => { activeMenu = null; $previewWindowStore = !$previewWindowStore; }} class="w-full text-left px-4 py-1.5 text-sm hover:bg-[var(--theme-border)] flex items-center justify-between whitespace-nowrap gap-4">{previewWindowOption.label}<Icon icon="mdi:check" class="text-sm {$previewWindowStore ? '' : 'invisible'}" /></button>
								{/if}
							</div>
						{/if}
					</div>
				</div>
			</div>
		</div>

		<div class="flex items-center gap-1.5">
			<CollaboratorAvatars />
			<NotificationsBell />
			<div class="mx-1 w-px h-5 bg-[var(--color-line)]"></div>
			<HeaderTypstLinks />
			<div class="mx-1 w-px h-5 bg-[var(--color-line)]"></div>
			{#if !isViewer}
				<PresentMenu onpresent={(layout) => (presentationLayout = layout)} />
			{/if}
			{#if canEdit}
				<HeaderIconButton icon="mdi:share-variant-outline" label="Share" onclick={() => (showShareModal = true)} />
			{/if}
			{#if canPublish}
				<HeaderIconButton icon="mdi:package-variant-closed" label="Publish as package" variant="primary" onclick={onPublish} />
			{/if}
			<HeaderIconButton icon="mdi:format-list-bulleted" label="Outline" active={$outlineVisibleStore} onclick={() => ($outlineVisibleStore = !$outlineVisibleStore)} />
			<HeaderIconButton icon="mdi:comment-outline" label="Comments" active={$commentsSidebarOpen} onclick={() => ($commentsSidebarOpen = !$commentsSidebarOpen)} />
			{#if !isViewer}
				<EditingModeSwitch {canEdit} />
			{/if}
			<div class="mx-1 w-px h-5 bg-[var(--color-line)]"></div>
			{#if !isViewer}
				<PreviewModeMenu />
			{/if}
			<HeaderExportMenu
				itemKey={`project:${projectId}`}
				isLatex={isLatexProject}
				sourceLabel={`Active .${isLatexFile ? 'tex' : 'typ'} file`}
				onexport={(format) => handleExport(format === 'source' ? 'typ' : format)}
				onprint={handlePrint}
			/>
		</div>
	</div>

	{#if isLatexFile}
		<LatexFormattingBar readOnly={!directEditing} uploadImage={uploadProjectImage} canComment={!isViewer} />
	{:else if activeFileKind === 'markdown'}
		<MarkdownFormattingBar readOnly={!directEditing} canComment={!isViewer} />
	{:else if plainFileLabels[activeFileKind]}
		<PlainFileBar readOnly={!directEditing} canComment={!isViewer} label={plainFileLabels[activeFileKind]} />
	{:else}
		<ProjectFormattingBar {projectId} {activeText} {directEditing} canComment={!isViewer} {onFilesChanged} onOpenPageSettings={() => (isPageSettingsOpen = true)} />
	{/if}
</header>

{#if isPageSettingsOpen}
	<PageSettingsModal onClose={() => (isPageSettingsOpen = false)} onApply={handlePageSettings} currentSettings={activeText ? readPageSettings(activeText.toString()) : {}} />
{/if}

{#if presentationLayout}
	<PresentationMode mode={presentationLayout} onClose={() => (presentationLayout = null)} />
{/if}

{#if showInfoModal}
	<InfoModal selectedInfo={{ id: projectId, type: 'project', name: projectName }} onClose={() => (showInfoModal = false)} />
{/if}

{#if showRenameModal}
	<PromptModal
		title="Rename project"
		label="Project name"
		icon="ph:pencil-simple"
		value={renameName}
		confirmLabel="Save"
		onsubmit={submitRename}
		onclose={() => showRenameModal = false}
	/>
{/if}

{#if showShareModal}
	<ShareModal itemId={projectId} kind="project" onClose={() => (showShareModal = false)} />
{/if}

{#if showGit}
	<GitModal {projectId} {isOwner} onchanged={onFilesChanged} onclose={() => (showGit = false)} />
{/if}

{#if canEdit}
	<InsertDialogs {imageLibrary} imageFormat={isLatexFile ? latexImageFormat : typstImageFormat} {activePath} />
{/if}

{#if showCitations}
	<CitationsModal kind="project" itemId={projectId} latex={isLatexFile} onchanged={onFilesChanged} onclose={() => (showCitations = false)} />
{/if}

{#if showDeleteModal}
	<ConfirmModal
		title="Delete project"
		message={`Delete this project and all its files? ${deletionNotice($trashRetentionStore)}`}
		confirmLabel="Delete"
		onconfirm={confirmDelete}
		onclose={() => showDeleteModal = false}
	/>
{/if}
