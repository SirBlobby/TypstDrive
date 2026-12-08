<script lang="ts">
	import { brandingStore } from '#lib/ts/themes/branding';
	import { recordOpened } from '#lib/ts/drive/recent';
	import { onMount, untrack } from 'svelte';
	import { get } from 'svelte/store';
	import { confirmLeavingWithUnsavedEdits } from '#lib/ts/collab/sync-status';
	import { beforeNavigate, goto } from '$app/navigation';
	import Editor from '#lib/components/Editor.svelte';
	import Preview from '#lib/components/Preview.svelte';
	import Toolbar from '#lib/components/Toolbar.svelte';
	import OutlineSidebar from '#lib/components/editor/OutlineSidebar.svelte';
	import DocFooter from '#lib/components/DocFooter.svelte';
	import { focusModeStore } from '#lib/ts/editor/writing-goals';
	import ErrorBanner from '#lib/components/ErrorBanner.svelte';
	import { doc, text, provider, initYjs, cleanupYjs, presenceSources } from '#lib/ts/collab/yjs-setup';
	import { createFollowController } from '#lib/ts/collab/follow';
	import type { Diagnostic, PagePoint } from '#lib/ts/preview/typst-api';
	import { locateError } from '#lib/ts/preview/error-location';
	import { cursorClickSync, revealOffset } from '#lib/ts/editor/preview-sync';
	import { page } from '$app/state';
	import EditorContextMenu from '#lib/components/editor/EditorContextMenu.svelte';
	import SlashCommandPalette from '#lib/components/editor/SlashCommandPalette.svelte';
	import SelectionFormatBar from '#lib/components/editor/SelectionFormatBar.svelte';
	import { slashSessionStore } from '#lib/ts/editor/slash/slash-session';
	import CommentHighlights from '#lib/components/comments/CommentHighlights.svelte';
	import SuggestionHighlights from '#lib/components/suggestions/SuggestionHighlights.svelte';
	import CommentsPanel from '#lib/components/comments/CommentsPanel.svelte';
	import { editorErrors, documentStatsStore, speakerNotesStore, commentsSidebarOpen, editorViewStore, outlineVisibleStore } from '#lib/ts/store';
	import { bibliographyChangedStore } from '#lib/ts/integrations/citations';
	import { layoutModeStore, previewVisibleStore, previewWindowStore, splitRatioStore } from '#lib/ts/preview/mode';
	import PreviewWindowHost from '#lib/components/editor/PreviewWindowHost.svelte';
	import SplitDivider from '#lib/components/editor/SplitDivider.svelte';
	import SourcePopupHeader from '#lib/components/editor/SourcePopupHeader.svelte';
	import { openThread, reviewExtensions } from '#lib/ts/review/extensions';
	import { suggestingModeStore, suggestionsStore } from '#lib/ts/review/suggestions';
	import { liveDraftStore } from '#lib/ts/review/suggestion-drafts';
	import { previewText } from '#lib/ts/review/suggestion-preview';
	import { remoteDraftsChangedStore, shareEditingMode } from '#lib/ts/review/live';
	import { endReviewSession, startReviewSession } from '#lib/ts/review/session';
	import type { DocumentRole } from '#lib/ts/sharing/document-role';
	import { documentLanguage, type DocumentLanguage } from '#lib/ts/editor/document-language';
	import { LspSession, activeLspSession } from '#lib/ts/editor/lsp/session.svelte';
	import { editorSettingsStore } from '#lib/ts/editor/settings';
	import { loadLspPolicy, lspEnabledStore } from '#lib/ts/editor/lsp/policy';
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

	const DRAFT_KEY = 'main';

	let live = $state.raw<LivePreview | null>(null);
	let svgs = $derived(live?.svgs ?? []);
	let errors = $derived(live?.errors ?? []);
	let draftsActive = $state(false);
	let initialized = $state(false);
	let documentTitle = $state('Untitled Document');
	let role = $state<DocumentRole>('viewer');
	let roleLoaded = $state(false);
	let language = $state<DocumentLanguage>('typst');

	let isViewer = $derived(roleLoaded && role === 'viewer');
	let canEdit = $derived(role === 'owner' || role === 'editor');
	let lspSession = $state.raw<LspSession | null>(null);
	let lspPath = $derived(`${page.params.id}.typ`);
	let canComment = $derived(role !== 'viewer');
	let showPreview = $derived($previewVisibleStore || isViewer);
	let previewPoppedOut = $derived($previewWindowStore && !isViewer);
	let outlinePath = $derived(language === 'latex' ? 'document.tex' : 'document.typ');
	let typingInPreview = $derived($editorSettingsStore.typeInPreview && $layoutModeStore === 'preview' && canEdit && language === 'typst');
	let canOpenErrors = $derived(!isViewer && (typingInPreview || $layoutModeStore !== 'preview'));
	let editorWidthClass = $derived(
		$layoutModeStore === 'preview' ? 'hidden' : $layoutModeStore === 'split' ? 'w-full min-w-0 md:w-0 md:flex-[var(--editor-grow)_1_0%]' : 'w-full min-w-0'
	);
	const typing = new PreviewTyping(
		() => live,
		() => {
			const view = get(editorViewStore);
			return view ? { view, path: undefined } : null;
		}
	);
	let codeVisible = $derived(!typingInPreview || typing.popup !== null);
	let editorContainerClass = $derived(
		typingInPreview
			? typing.popup
				? sourcePopupClass
				: hiddenSourceClass
			: `flex flex-col relative min-h-[50%] md:min-h-0 bg-transparent ${editorWidthClass}`
	);
	const editorExtensions = [reviewExtensions(), cursorClickSync(syncPreviewToCursor), caretFollower(followCaret), previewTypingKeys((view, direction, extend) => typing.moveVertically(view, direction, extend))];
	let jumpTo = $state<(PagePoint & { seq: number }) | null>(null);

	const pageMarks = new PageMarks(() => live);

	function markSources(): MarkSource[] {
		return doc && text ? [{ path: undefined, fileId: null, doc, text, awareness: provider?.awareness }] : [];
	}

	function followCaret(edited: boolean) {
		if (typingInPreview) typing.followCursor(edited);
	}

	async function syncPreviewToCursor(offset: number) {
		if (!$editorSettingsStore.previewSync || language === 'latex' || !live || typingInPreview) return;
		const [position] = await live.jump(undefined, offset);
		if (position) jumpTo = { ...position, seq: (jumpTo?.seq ?? 0) + 1 };
	}

	async function syncCursorToPreview(point: PagePoint, gesture?: PageGesture) {
		if (!live || language === 'latex' || (!typingInPreview && !$editorSettingsStore.previewSync)) return;
		typing.imageSelected = false;
		const target = await live.click(point, typingInPreview ? 'nearest' : undefined);
		if (typingInPreview && !target) typing.focusEnd();
		if (target?.kind === 'page') jumpTo = { ...target, seq: (jumpTo?.seq ?? 0) + 1 };
		if (target?.kind !== 'source' || !$editorViewStore) return;
		if (typingInPreview && gesture && typing.applyGesture(target, gesture)) return;
		revealOffset($editorViewStore, target.offset);
		if (!typingInPreview || target.editable) return;
		if (startsImageCall(text?.toString() ?? '', target.offset)) typing.imageSelected = true;
		else typing.openPopup({ reason: 'code', message: CODE_TEXT_MESSAGE });
	}

	function jumpToOffset(offset: number) {
		if ($editorViewStore) revealOffset($editorViewStore, offset);
		syncPreviewToCursor(offset);
	}

	function locateInSource(error: Diagnostic) {
		if (draftsActive || !text || (error.file && error.file !== live?.entrypoint)) return null;
		return locateError(text.toString(), error);
	}

	function openError(error: Diagnostic) {
		if ($editorViewStore && error.from != null && locateInSource(error)) revealOffset($editorViewStore, error.from);
		if (typingInPreview) typing.openPopup({ reason: 'error', message: error.message });
	}

	function updateDrafts() {
		if (!live || !text || !doc || !canEdit) return;
		const preview = previewText({ doc, text, awareness: provider?.awareness });
		draftsActive = preview !== text.toString();
		live.setDrafts(draftsActive ? { [DRAFT_KEY]: preview } : null);
	}

	$effect(() => {
		const docId = page.params.id;
		if (!initialized || !docId) return;
		const preview = untrack(() => new LivePreview({ kind: 'document', id: docId }, $userStore?.id ?? null));
		live = preview;
		return () => {
			preview.close();
			live = null;
		};
	});

	$effect(() => {
		if (!live) return;
		const entry = live.entrypoint;
		$editorErrors = draftsActive ? [] : live.errors.filter((error) => !error.file || error.file === entry);
		if (live.stats) $documentStatsStore = live.stats;
		$speakerNotesStore = live.notes;
	});

	$effect(() => {
		if (!typingInPreview) untrack(() => typing.reset());
	});

	$effect(() => {
		if ($bibliographyChangedStore === 0) return;
		untrack(() => {
			live?.refresh();
			lspSession?.restart();
		});
	});

	$effect(() => {
		const docId = page.params.id;
		if (!initialized || !roleLoaded || !canEdit || language !== 'typst' || !docId || !$lspEnabledStore || !codeVisible) return;
		const session = untrack(
			() => new LspSession({ path: `/api/lsp/${docId}`, files: () => (text ? [{ path: `${docId}.typ`, text }] : []) })
		);
		lspSession = session;
		activeLspSession.set(session);
		return () => {
			session.close();
			lspSession = null;
			activeLspSession.set(null);
		};
	});

	$effect(() => {
		if (roleLoaded) shareEditingMode(isViewer ? 'viewing' : $suggestingModeStore ? 'suggesting' : 'editing');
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

	beforeNavigate(confirmLeavingWithUnsavedEdits);

	onMount(() => {
		loadLspPolicy();
		const docId = page.params.id;
		if (!docId) return;
		recordOpened('document', docId);
		const linkedComment = page.url.searchParams.get('comment');
		if (linkedComment) openThread(linkedComment);

		startReviewSession({
			scope: 'document',
			scopeId: docId,
			fileId: null,
			sourceFor: () => (doc && text ? { doc, text, awareness: provider?.awareness } : null),
			filePath: () => '',
			openFile: () => {}
		});

		fetch(`/api/docs/${docId}`)
			.then(res => res.json())
			.then(doc => {
				if (doc?.language === 'drawing') {
					goto(`/drawing/${docId}`, { replaceState: true });
					return;
				}
				if (doc && doc.title) {
					documentTitle = doc.title;
				}
				role = doc?.effective_role ?? 'viewer';
				useItemWorkspace(`/doc/${docId}`, doc, $userStore?.id);
				language = documentLanguage(doc?.language);
				roleLoaded = true;
				suggestingModeStore.set(role === 'suggester');
			})
			.catch(err => console.error("Failed to fetch document:", err));

		initYjs(docId);
		initialized = true;
		const stopFollowController = createFollowController({ sources: presenceSources });

		text?.observe(updateDrafts);

		return () => {
			text?.unobserve(updateDrafts);
			endReviewSession();
			stopFollowController();
			cleanupYjs();
		};
	});
</script>

<svelte:head>
	<title>{documentTitle} - {$brandingStore.site_name}</title>
	<meta name="description" content={`Editing ${documentTitle} in ${$brandingStore.site_name}.`} />
	<meta property="og:title" content={`${documentTitle} - ${$brandingStore.site_name}`} />
</svelte:head>

<div class="flex flex-col h-screen relative" class:focus-mode={$focusModeStore}>
	<div data-focus-hidden class="contents">
		<Toolbar title={documentTitle} docId={page.params.id ?? ''} {role} {language} />
	</div>

	<main class="flex-1 flex flex-col md:flex-row overflow-hidden relative" style="--editor-grow: {$splitRatioStore}; --preview-grow: {1 - $splitRatioStore}">

		{#if $outlineVisibleStore && !isViewer && initialized}
			<div data-focus-hidden class="contents">
				<OutlineSidebar {text} filePath={outlinePath} onJump={jumpToOffset} />
			</div>
		{/if}

		{#if !isViewer}
		<div class={editorContainerClass} data-focus-editor>
			{#if typingInPreview && typing.popup}
				<SourcePopupHeader popup={typing.popup} onClose={() => typing.closePopup()} />
			{/if}
			{#if initialized && roleLoaded}
				<Editor extensions={editorExtensions} {language} lsp={lspSession} {lspPath} slash={{ insertDialogs: role === 'owner' || role === 'editor', embedDocuments: role === 'owner' || role === 'editor', canComment }} />
				<CommentHighlights />
				<SuggestionHighlights />
			{/if}
		</div>
		{/if}

		{#if !isViewer && showPreview && $layoutModeStore === 'split'}
			<div data-focus-hidden class="contents">
				<SplitDivider />
			</div>
		{/if}

		{#if showPreview}
		<div class="{isViewer || $layoutModeStore === 'preview' ? 'w-full' : 'w-full md:w-0 md:flex-[var(--preview-grow)_1_0%]'} min-w-0 relative bg-[var(--color-surface)] min-h-[50%] md:min-h-0 flex flex-col" data-focus-hidden>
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
		</div>
		{/if}

		{#if previewPoppedOut}
			<PreviewWindowHost {svgs} {errors} {jumpTo} title={documentTitle} onPageClick={syncCursorToPreview} />
		{/if}

		{#if $commentsSidebarOpen}
			<div data-focus-hidden class="contents">
				<CommentsPanel {canComment} canReview={role === 'owner' || role === 'editor'} isOwner={role === 'owner'} onClose={() => ($commentsSidebarOpen = false)} />
			</div>
		{/if}
	</main>

	<DocFooter goalKey={isViewer ? '' : `document:${page.params.id}`} />
</div>

{#if initialized && !isViewer}
	<EditorContextMenu {canComment} />
	<SlashCommandPalette />
	{#if typingInPreview}
		<PageMarkTracker marks={pageMarks} sources={markSources} />
	{/if}
	{#if typingInPreview && !typing.popup}
		<PageObjectBar {typing} />
		<SelectionFormatBar selection={typing.selection} insertDialogs={canEdit} embedDocuments={canEdit} {canComment} />
	{/if}
{/if}
