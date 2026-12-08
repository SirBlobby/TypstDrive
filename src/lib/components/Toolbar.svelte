<script lang="ts">
	import { exportTypst, type ExportFormat } from '#lib/ts/preview/typst-api';
	import { isMuted, setMuted } from '#lib/ts/account/notifications';
	import NotificationsBell from '#lib/components/notifications/NotificationsBell.svelte';
	import { downloadBlob, exportWithPandoc, printPdf } from '#lib/ts/preview/file-exports';
	import { applyPageSettings, readPageSettings } from '#lib/ts/editor/page-settings';
	import { text } from '#lib/ts/collab/yjs-setup';
	import { editorViewStore, commentsSidebarOpen, outlineVisibleStore } from '../ts/store';
	import { saveVersion } from '#lib/ts/review/versions';
	import { SAVE_STATUS_VISIBLE_MS, saveStatusIcons, saveStatusLabels, type SaveStatus } from '#lib/ts/review/save-status';
	import { goto } from '$app/navigation';
	import ShareModal from './ShareModal.svelte';
	import DocumentAssetsModal from './DocumentAssetsModal.svelte';
	import CitationsModal from './citations/CitationsModal.svelte';
	import PageSettingsModal from './PageSettingsModal.svelte';
	import PresentationMode from "./PresentationMode.svelte";
	import PresentMenu from "./presentation/PresentMenu.svelte";
	import type { PresentationLayout } from "#lib/ts/preview/presentation-sync";
	import { currentKeybind } from '#lib/ts/editor/keybinds/keybinds-store';
	import { editShortcuts, matchesKeybind, shortcutText } from '#lib/ts/editor/keybinds/key-format';
	import InfoModal from './drive/InfoModal.svelte';
	import CollaboratorAvatars from './editor/CollaboratorAvatars.svelte';
	import EditingModeSwitch from './editor/EditingModeSwitch.svelte';
	import PreviewModeMenu from './editor/PreviewModeMenu.svelte';
	import { previewWindowOption, previewWindowStore } from '#lib/ts/preview/mode';
	import HeaderIconButton from './editor/header/HeaderIconButton.svelte';
	import HeaderTypstLinks from './editor/header/HeaderTypstLinks.svelte';
	import HeaderExportMenu from './editor/header/HeaderExportMenu.svelte';
	import MenuExportItems from './editor/header/MenuExportItems.svelte';
	import FormattingBar from './editor/FormattingBar.svelte';
	import { userStore } from '#lib/ts/account/auth';
	import { duplicateItem, duplicatePath } from '#lib/ts/drive/duplicates';
	import LatexFormattingBar from './editor/LatexFormattingBar.svelte';
	import { uploadDocumentFile } from '#lib/ts/editor/document-uploads';
	import InsertDialogs from './editor/insert/InsertDialogs.svelte';
	import { insertDialogStore, insertOptions } from '#lib/ts/editor/insert-dialog';
	import { openFind, openReplace } from '#lib/ts/editor/insert';
	import { formatBeforeSave, formatDocument } from '#lib/ts/editor/format';
	import { editorSettingsStore } from '#lib/ts/editor/settings';
	import { focusModeStore } from '#lib/ts/editor/writing-goals';
	import PromptModal from './PromptModal.svelte';
	import ConfirmModal from './ConfirmModal.svelte';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import { redoEdit, undoEdit } from '#lib/ts/editor/undo';
	import type { DocumentRole } from '#lib/ts/sharing/document-role';
	import { suggestingModeStore } from '#lib/ts/review/suggestions';
	import { deletionNotice, trashRetentionStore } from '#lib/ts/drive/trash';
	import { sourceExtension, type DocumentLanguage } from '#lib/ts/editor/document-language';
	import { buildPageActions, registerPageActions } from '#lib/ts/editor/slash/page-actions';
	import { documentImageLibrary, latexImageFormat, typstImageFormat } from '#lib/ts/editor/image-library';
	import { latexFileReference } from '#lib/ts/editor/latex-file-reference';
	import { untrack } from 'svelte';

	let isShareModalOpen = $state(false);
	let isAssetsModalOpen = $state(false);
	let isCitationsOpen = $state(false);
	let unsharedFileCount = $state(0);

	async function checkUnsharedFiles() {
		if (!docId || !isOwner) return;
		try {
			const [collaboratorsRes, filesRes] = await Promise.all([
				fetch(`/api/docs/${docId}/collaborators`),
				fetch(`/api/docs/${docId}/files`)
			]);
			if (!collaboratorsRes.ok || !filesRes.ok) return;
			const collaborators = await collaboratorsRes.json();
			const files: { name: string; shared_with_collaborators: boolean }[] = await filesRes.json();
			unsharedFileCount = collaborators.length === 0
				? 0
				: files.filter((file) => !file.shared_with_collaborators && !/\.(ttf|otf)$/i.test(file.name)).length;
		} catch {}
	}

	$effect(() => {
		checkUnsharedFiles();
	});
	let isPageSettingsOpen = $state(false);
	let presentationLayout = $state<PresentationLayout | null>(null);
	
	let { title = 'Untitled Document', docId = undefined, role = 'viewer', language = 'typst' }: { title?: string, docId?: string, role?: DocumentRole, language?: DocumentLanguage } = $props();

	let isLatex = $derived(language === 'latex');

	async function uploadLatexImage(file: File) {
		if (!docId) {
			alert('Please save the document before uploading images.');
			return null;
		}
		const uploaded = await uploadDocumentFile(docId, file);
		return uploaded?.filename ?? null;
	}
	let sourceFileExtension = $derived(sourceExtension(language));
	let readOnly = $derived(role !== 'owner' && role !== 'editor');
	let isOwner = $derived(role === 'owner');
	let directEditing = $derived(!readOnly && !$suggestingModeStore);
	let canComment = $derived(role === 'owner' || role === 'editor' || role === 'suggester');

	function handleExport(format: ExportFormat | 'source') {
		if (!text) return;
		const content = text.toString();
		const safeTitle = title.replace(/[^a-z0-9_-]/gi, '_');

		if (format === 'source') {
			downloadBlob(new Blob([content], { type: 'text/plain;charset=utf-8' }), `${safeTitle}.${sourceFileExtension}`);
			return;
		}

		exportTypst(content, format, safeTitle, docId).catch((e) => {
			console.error(`Export to ${format} failed:`, e);
			alert(`Failed to export as ${format.toUpperCase()}`);
		});
	}

	let saveStatus = $state<SaveStatus>('idle');
	let saveStatusTimer: ReturnType<typeof setTimeout> | undefined;

	async function handleSaveVersion() {
		if (!docId) return;
		saveStatus = 'saving';
		await formatBeforeSave($editorViewStore);
		try {
			const result = await saveVersion(docId);
			saveStatus = result.created ? 'saved' : 'unchanged';
		} catch (err) {
			console.error(err);
			saveStatus = 'error';
		}
		clearTimeout(saveStatusTimer);
		saveStatusTimer = setTimeout(() => (saveStatus = 'idle'), SAVE_STATUS_VISIBLE_MS);
	}


	function handlePrint() {
		if (text) printPdf({ text: text.toString(), document_id: docId });
	}

	function handlePandocExport(format: string) {
		if (text && docId) exportWithPandoc(format, { text: text.toString(), document_id: docId }, title.replace(/[^a-z0-9_-]/gi, '_'));
	}

	function insertLinkedFile(file: { name: string }) {
		isAssetsModalOpen = false;
		const view = $editorViewStore;
		if (!view) return;
		const selection = view.state.selection.main;
		const replacement = isLatex ? latexFileReference(file.name) : `#image("${file.name}")\n`;
		view.dispatch({
			changes: { from: selection.from, to: selection.to, insert: replacement },
			selection: { anchor: selection.from + replacement.length }
		});
		view.focus();
	}

	function handlePageSettings(settings: Record<string, string>, docSettings: Record<string, string>) {
		if (text) applyPageSettings(text, settings, docSettings);
	}

	let isMenuOpen = $state(false);
	let activeMenu = $state<string | null>(null);
	let showInfoModal = $state(false);
	let showRenameModal = $state(false);
	let showDeleteModal = $state(false);
	let renameTitle = $state("");
	$effect(() => { renameTitle = title; });
	function openInfo() {
		showInfoModal = true;
	}

	function openRename() {
		renameTitle = title;
		showRenameModal = true;
	}

	function submitRename(newTitle: string) {
		if (newTitle && newTitle !== title) {
			fetch(`/api/docs/${docId}`, {
				method: 'PATCH',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({ title: newTitle })
			}).then(res => {
				if (res.ok) {
					window.location.reload();
				}
			});
		}
		showRenameModal = false;
	}

	function confirmDelete() {
		fetch(`/api/docs/${docId}`, { method: 'DELETE' }).then(res => {
			if (res.ok) goto('/drive');
		});
	}

	async function makeCopy() {
		if (!docId) return;
		try {
			const copyId = await duplicateItem('document', docId);
			window.location.assign(duplicatePath('document', copyId));
		} catch (err) {
			alert((err as Error).message);
		}
	}

	function deleteDoc() {
		showDeleteModal = true;
	}

	function handleShortcut(event: KeyboardEvent) {
		if (matchesKeybind(currentKeybind('saveVersion'), event)) {
			event.preventDefault();
			if (!readOnly) handleSaveVersion();
		}
	}

	$effect(() => {
		const canEdit = !readOnly;
		const actions = buildPageActions({
			sourceLabel: `${sourceFileExtension.toUpperCase()} source file`,
			canEdit,
			isLatex,
			exportAs: handleExport,
			exportConverted: handlePandocExport,
			print: handlePrint,
			openShare: canEdit ? () => (isShareModalOpen = true) : undefined,
			openPresentation: canEdit ? () => (presentationLayout = 'audience') : undefined,
			openSpeakerView: canEdit ? () => (presentationLayout = 'speaker') : undefined,
			openPageSettings: directEditing && !isLatex ? () => (isPageSettingsOpen = true) : undefined,
			openCitations: canEdit && docId ? () => (isCitationsOpen = true) : undefined,
			openInfo: docId ? openInfo : undefined,
			openHistory: canEdit && docId ? () => goto(`/doc/${docId}/history`) : undefined,
			saveVersion: canEdit && docId ? handleSaveVersion : undefined,
			makeCopy: $userStore && docId ? makeCopy : undefined,
			rename: isOwner && docId ? openRename : undefined
		});
		return untrack(() => registerPageActions(actions));
	});

	function handleWindowClick(e: MouseEvent) {
		const target = e.target as HTMLElement;
		if (!target.closest('.action-menu-container')) {
			isMenuOpen = false;
			activeMenu = null;
		}
	}

	function handleUndo() {
		activeMenu = null;
		if ($editorViewStore) undoEdit($editorViewStore);
	}

	function handleRedo() {
		activeMenu = null;
		if ($editorViewStore) redoEdit($editorViewStore);
	}

	let muted = $state(false);

	$effect(() => {
		const itemId = docId;
		if (itemId) isMuted('document', itemId).then((value) => (muted = value));
	});

	async function toggleMuted() {
		activeMenu = null;
		const itemId = docId;
		if (!itemId) return;
		try {
			await setMuted('document', itemId, !muted);
			muted = !muted;
		} catch (error) {
			alert((error as Error).message);
		}
	}
</script>

<svelte:window onclick={handleWindowClick} onkeydown={handleShortcut} />

<header class="flex flex-col border-b border-[var(--theme-border)] bg-[var(--theme-bg)] text-[var(--theme-text)] backdrop-blur-md select-none w-full relative z-[70]" style="background-color: var(--theme-bg); color: var(--theme-text); border-color: var(--theme-border);">
	
	<div class="flex items-center justify-between px-4 py-2.5">
		<div class="flex items-center gap-3">
			<button 
				onclick={() => goto('/drive')} 
				class="p-1.5 text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] rounded-md hover:bg-[var(--color-surface-sunken)] transition-colors"
				aria-label="Back to dashboard"
				title="Drive"
			>
				<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m15 18-6-6 6-6"/></svg>
			</button>
			
			<div class="flex flex-col gap-0.5">
				<div class="flex items-center gap-2">
					<h1 class="text-[16px] font-semibold text-[var(--color-ink)] tracking-tight truncate max-w-[200px] md:max-w-xs" title={title}>
						{title}
					</h1>
					{#if saveStatus !== 'idle'}
						<span class="flex items-center gap-1 text-xs {saveStatus === 'error' ? 'text-[var(--color-danger)]' : 'text-[var(--color-ink-muted)]'}">
							<Icon icon={saveStatusIcons[saveStatus]} class="text-sm {saveStatus === 'saving' ? 'animate-spin' : ''}" />
							{saveStatusLabels[saveStatus]}
						</span>
					{/if}
				</div>

				<div class="flex items-center gap-0.5 text-[13px] font-medium text-[var(--color-ink-muted)] -ml-1 action-menu-container">
					<div class="relative">
						<button 
							onclick={(e) => { e.stopPropagation(); activeMenu = activeMenu === 'file' ? null : 'file'; }} 
							class="px-2 py-0.5 rounded transition-colors {activeMenu === 'file' ? 'bg-[var(--theme-border)] text-[var(--theme-text)]' : 'hover:bg-[var(--theme-border)]'}"
						>
							File
						</button>
						{#if activeMenu === 'file'}
							<div class="absolute left-0 top-full mt-1 w-48 bg-[var(--theme-bg)] rounded-xl shadow-xl border border-[var(--theme-border)] py-1 z-[100] max-h-[calc(100vh-8rem)] overflow-y-auto">
								<button onclick={() => { activeMenu = null; goto('/drive'); }} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)]">New / Open</button>
								<button onclick={() => { activeMenu = null; openInfo(); }} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)]">Document Info</button>
								{#if docId && $userStore}
								<button onclick={() => { activeMenu = null; makeCopy(); }} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)]">Make a Copy</button>
								{/if}
								{#if !readOnly}
								<div class="h-px bg-[var(--theme-border)] my-1"></div>
								<button onclick={() => { activeMenu = null; handleSaveVersion(); }} disabled={saveStatus === 'saving'} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)] flex items-center justify-between">Save Version <span class="text-xs opacity-60">{shortcutText(currentKeybind('saveVersion'))}</span></button>
								<button onclick={toggleMuted} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)] flex items-center justify-between gap-4 whitespace-nowrap">Mute notifications<Icon icon="mdi:check" class="text-sm {muted ? '' : 'invisible'}" /></button>
								<div class="h-px bg-[var(--theme-border)] my-1"></div>
								{#if isOwner}
								<button onclick={() => { activeMenu = null; openRename(); }} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)]">Rename</button>
								{/if}
								<button onclick={() => { activeMenu = null; isShareModalOpen = true; }} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)]">Share</button>
								{#if !isLatex}
								<div class="h-px bg-[var(--theme-border)] my-1"></div>
								<button onclick={() => { activeMenu = null; isPageSettingsOpen = true; }} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)]">Page Settings</button>
								{/if}
								{/if}
								<MenuExportItems
									sourceLabel={`.${sourceFileExtension} source`}
									showConversions={!isLatex}
									onPrint={() => { activeMenu = null; handlePrint(); }}
									onExport={(format) => { activeMenu = null; handleExport(format); }}
									onConvert={(format) => { activeMenu = null; handlePandocExport(format); }}
								/>
								{#if isOwner}
								<div class="h-px bg-[var(--theme-border)] my-1"></div>
								<button onclick={() => { activeMenu = null; deleteDoc(); }} class="w-full text-left px-4 py-1.5 text-sm text-[var(--color-danger)] hover:bg-[var(--color-danger)]/10">Delete</button>
								{/if}
							</div>
						{/if}
					</div>

					{#if !readOnly}
					<div class="relative">
						<button 
							onclick={(e) => { e.stopPropagation(); activeMenu = activeMenu === 'edit' ? null : 'edit'; }} 
							class="px-2 py-0.5 rounded transition-colors {activeMenu === 'edit' ? 'bg-[var(--theme-border)] text-[var(--theme-text)]' : 'hover:bg-[var(--theme-border)]'}"
						>
							Edit
						</button>
						{#if activeMenu === 'edit'}
							<div class="absolute left-0 top-full mt-1 min-w-48 w-max bg-[var(--theme-bg)] rounded-xl shadow-xl border border-[var(--theme-border)] py-1 z-[100]">
								<button onclick={handleUndo} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)] flex items-center justify-between gap-4 whitespace-nowrap">Undo <span class="text-xs opacity-60">{shortcutText(editShortcuts.undo)}</span></button>
								<button onclick={handleRedo} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)] flex items-center justify-between gap-4 whitespace-nowrap">Redo <span class="text-xs opacity-60">{shortcutText(editShortcuts.redo)}</span></button>
								<div class="h-px bg-[var(--theme-border)] my-1"></div>
								<button onclick={() => { activeMenu = null; document.execCommand('cut'); }} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)] flex items-center justify-between gap-4 whitespace-nowrap">Cut <span class="text-xs opacity-60">{shortcutText(editShortcuts.cut)}</span></button>
								<button onclick={() => { activeMenu = null; document.execCommand('copy'); }} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)] flex items-center justify-between gap-4 whitespace-nowrap">Copy <span class="text-xs opacity-60">{shortcutText(editShortcuts.copy)}</span></button>
								<button onclick={() => { activeMenu = null; navigator.clipboard.readText().then(t => document.execCommand('insertText', false, t)); }} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)] flex items-center justify-between gap-4 whitespace-nowrap">Paste <span class="text-xs opacity-60">{shortcutText(editShortcuts.paste)}</span></button>
								<div class="h-px bg-[var(--theme-border)] my-1"></div>
								<button onclick={() => { activeMenu = null; if ($editorViewStore) openFind($editorViewStore); }} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)] flex items-center justify-between gap-4 whitespace-nowrap">Find <span class="text-xs opacity-60">{shortcutText(currentKeybind('find'))}</span></button>
								<button onclick={() => { activeMenu = null; if ($editorViewStore) openReplace($editorViewStore); }} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)] flex items-center justify-between gap-4 whitespace-nowrap">Search and Replace <span class="text-xs opacity-60">{shortcutText(currentKeybind('replace'))}</span></button>
								{#if directEditing && !isLatex}
									<div class="h-px bg-[var(--theme-border)] my-1"></div>
									<button onclick={() => { activeMenu = null; if ($editorViewStore) formatDocument($editorViewStore); }} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)] flex items-center justify-between gap-4 whitespace-nowrap">Format document <span class="text-xs opacity-60">{shortcutText(currentKeybind('formatDocument'))}</span></button>
								{/if}
							</div>
						{/if}
					</div>
					{/if}

					{#if !readOnly}
					<div class="relative">
						<button
							onclick={(e) => { e.stopPropagation(); activeMenu = activeMenu === 'insert' ? null : 'insert'; }}
							class="px-2 py-0.5 rounded transition-colors {activeMenu === 'insert' ? 'bg-[var(--theme-border)] text-[var(--theme-text)]' : 'hover:bg-[var(--theme-border)]'}"
						>
							Insert
						</button>
						{#if activeMenu === 'insert'}
							<div class="absolute left-0 top-full mt-1 w-48 bg-[var(--theme-bg)] rounded-xl shadow-xl border border-[var(--theme-border)] py-1 z-[100]">
								{#each insertOptions as option (option.dialog)}
									<button onclick={() => { activeMenu = null; insertDialogStore.set(option.dialog); }} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)] flex items-center gap-2">
										<Icon icon={option.icon} class="text-base" />
										{option.label}
									</button>
								{/each}
								{#if docId}
									<div class="h-px bg-[var(--theme-border)] my-1"></div>
									<button onclick={() => { activeMenu = null; isCitationsOpen = true; }} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)] flex items-center gap-2">
										<Icon icon="ph:quotes" class="text-base" />
										Citation
									</button>
								{/if}
							</div>
						{/if}
					</div>
					{/if}

					<div class="relative">
						<button 
							onclick={(e) => { e.stopPropagation(); activeMenu = activeMenu === 'view' ? null : 'view'; }} 
							class="px-2 py-0.5 rounded transition-colors {activeMenu === 'view' ? 'bg-[var(--theme-border)] text-[var(--theme-text)]' : 'hover:bg-[var(--theme-border)]'}"
						>
							View
						</button>
						{#if activeMenu === 'view'}
							<div class="absolute left-0 top-full mt-1 min-w-48 w-max bg-[var(--theme-bg)] rounded-xl shadow-xl border border-[var(--theme-border)] py-1 z-[100]">
								{#if role !== 'viewer'}
									<button onclick={() => { activeMenu = null; $outlineVisibleStore = !$outlineVisibleStore; }} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)] flex items-center justify-between whitespace-nowrap gap-4">Outline<Icon icon="mdi:check" class="text-sm {$outlineVisibleStore ? '' : 'invisible'}" /></button>
									{#if $editorSettingsStore.writingGoals}
										<button onclick={() => { activeMenu = null; focusModeStore.update((focused) => !focused); }} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)] flex items-center justify-between whitespace-nowrap gap-4">Focus mode <span class="text-xs opacity-60">{shortcutText(currentKeybind('focusMode'))}</span></button>
									{/if}
								{/if}
								{#if !readOnly}
									<button onclick={() => { activeMenu = null; goto(`/doc/${docId}/history`); }} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)] flex items-center justify-between">
										Version History
									</button>
								{/if}
								{#if canComment}
									<div class="h-px bg-[var(--theme-border)] my-1"></div>
									<button onclick={() => { activeMenu = null; $previewWindowStore = !$previewWindowStore; }} class="w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)] flex items-center justify-between whitespace-nowrap gap-4">
										{previewWindowOption.label}
										<Icon icon="mdi:check" class="text-sm {$previewWindowStore ? '' : 'invisible'}" />
									</button>
								{/if}
							</div>
						{/if}
					</div>
				</div>
			</div>
		</div>

		<div class="flex items-center gap-1.5">
			<CollaboratorAvatars />
			<div class="mx-1 w-px h-5 bg-[var(--color-line)]"></div>
			<NotificationsBell />
			<HeaderTypstLinks />
			<div class="mx-1 w-px h-5 bg-[var(--color-line)]"></div>
			{#if !readOnly}
				<HeaderIconButton icon="mdi:history" label="Version history" onclick={() => goto(`/doc/${docId}/history`)} />
				<PresentMenu onpresent={(layout) => (presentationLayout = layout)} />
				<HeaderIconButton icon="mdi:share-variant-outline" label="Share" onclick={() => (isShareModalOpen = true)} />
			{/if}
			{#if role !== 'viewer'}
				<HeaderIconButton icon="mdi:format-list-bulleted" label="Outline" active={$outlineVisibleStore} onclick={() => ($outlineVisibleStore = !$outlineVisibleStore)} />
			{/if}
			<HeaderIconButton icon="mdi:comment-outline" label="Comments" active={$commentsSidebarOpen} onclick={() => ($commentsSidebarOpen = !$commentsSidebarOpen)} />
			{#if canComment}
				<EditingModeSwitch canEdit={!readOnly} />
			{/if}
			<div class="mx-1 w-px h-5 bg-[var(--color-line)]"></div>
			{#if canComment}
				<PreviewModeMenu />
			{/if}
			<HeaderExportMenu itemKey={docId ? `document:${docId}` : ''} isLatex={isLatex} sourceLabel={`${sourceFileExtension.toUpperCase()} source`} onexport={handleExport} onprint={handlePrint} />
		</div>
	</div>

	{#if isLatex}
		<LatexFormattingBar
			readOnly={!directEditing}
			uploadImage={uploadLatexImage}
			{canComment}
			{unsharedFileCount}
			onOpenAssets={docId ? () => (isAssetsModalOpen = true) : undefined}
		/>
	{:else}
		<FormattingBar
			{docId}
			readOnly={!directEditing}
			{canComment}
			{unsharedFileCount}
			onOpenAssets={() => (isAssetsModalOpen = true)}
			onOpenPageSettings={() => (isPageSettingsOpen = true)}
		/>
	{/if}
</header>

{#if docId && !readOnly}
	<InsertDialogs {docId} imageLibrary={documentImageLibrary(docId)} imageFormat={isLatex ? latexImageFormat : typstImageFormat} />
{/if}

{#if isShareModalOpen}
	<ShareModal itemId={docId} kind="document" onClose={() => { isShareModalOpen = false; checkUnsharedFiles(); }} />
{/if}

{#if isCitationsOpen && docId}
	<CitationsModal kind="document" itemId={docId} latex={isLatex} onclose={() => (isCitationsOpen = false)} />
{/if}

{#if isAssetsModalOpen && docId}
	<DocumentAssetsModal {docId} canEdit={!readOnly} onInsert={insertLinkedFile} onClose={() => { isAssetsModalOpen = false; checkUnsharedFiles(); }} />
{/if}

{#if isPageSettingsOpen}
	<PageSettingsModal onClose={() => (isPageSettingsOpen = false)} onApply={handlePageSettings} currentSettings={text ? readPageSettings(text.toString()) : {}} />
{/if}

{#if presentationLayout}
	<PresentationMode mode={presentationLayout} onClose={() => (presentationLayout = null)} />
{/if}



{#if showInfoModal && docId}
	<InfoModal selectedInfo={{ id: docId, type: 'document', title }} onClose={() => (showInfoModal = false)} />
{/if}

{#if showRenameModal}
	<PromptModal
		title="Rename"
		label="New name"
		icon="ph:pencil-simple"
		value={renameTitle}
		confirmLabel="Save"
		onsubmit={submitRename}
		onclose={() => showRenameModal = false}
	/>
{/if}

{#if showDeleteModal}
	<ConfirmModal
		title="Delete document"
		message={`Are you sure you want to delete this document? ${deletionNotice($trashRetentionStore)}`}
		confirmLabel="Delete"
		onconfirm={confirmDelete}
		onclose={() => showDeleteModal = false}
	/>
{/if}
