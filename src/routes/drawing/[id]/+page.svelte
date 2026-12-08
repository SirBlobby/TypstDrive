<script lang="ts">
	import { onMount } from 'svelte';
	import NotificationsBell from '#lib/components/notifications/NotificationsBell.svelte';
	import { builtInTemplates, parseTemplateParameter } from '#lib/ts/drawing/templates';
	import { recordOpened } from '#lib/ts/drive/recent';
	import { beforeNavigate, goto } from '$app/navigation';
	import { page } from '$app/state';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import ExcalidrawCanvas, { type DrawingExporter } from '#lib/components/drawing/ExcalidrawCanvas.svelte';
	import CollaboratorAvatars from '#lib/components/editor/CollaboratorAvatars.svelte';
	import ShareModal from '#lib/components/ShareModal.svelte';
	import DocFooter from '#lib/components/DocFooter.svelte';
	import PromptModal from '#lib/components/PromptModal.svelte';
	import DrawingHistoryDialog from '#lib/components/drawing/DrawingHistoryDialog.svelte';
	import { darkModeStore } from '#lib/ts/store';
	import { userStore } from '#lib/ts/account/auth';
	import { useItemWorkspace } from '#lib/ts/account/workspace';
	import { confirmLeavingWithUnsavedEdits } from '#lib/ts/collab/sync-status';
	import { DrawingSession } from '#lib/ts/drawing/session';
	import { imageFileName, PNG_ENABLED_KEY, removeOldDriveCopies, saveDrawingImages } from '#lib/ts/drawing/image-copies';

	const EXPORT_DELAY_MS = 4000;
	const FIRST_SAVE_DELAY_MS = 1500;
	const documentId = page.params.id ?? '';

	let session = $state<DrawingSession | null>(null);
	let exporter = $state.raw<DrawingExporter | null>(null);
	let savedOnOpen = false;
	let title = $state('Drawing');
	let role = $state('viewer');
	let pngEnabled = $state(false);
	let showShare = $state(false);
	let showMenu = $state(false);
	let showRename = $state(false);
	let showHistory = $state(false);
	let renameError = $state('');
	let importInput: HTMLInputElement | undefined = $state();
	let canEdit = $derived(role === 'owner' || role === 'editor');
	let isOwner = $derived(role === 'owner');

	beforeNavigate(confirmLeavingWithUnsavedEdits);

	async function saveCopies() {
		if (!exporter || !session || !canEdit) return;
		const svg = await exporter.svg();
		const png = pngEnabled ? await exporter.png() : null;
		await saveDrawingImages(documentId, svg, png);
	}

	async function rename(newTitle: string) {
		const trimmed = newTitle.trim();
		if (!trimmed) return;
		const response = await fetch(`/api/docs/${documentId}`, { method: 'PATCH', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ title: trimmed }) });
		if (!response.ok) {
			renameError = (await response.text()) || 'Could not rename the drawing';
			return;
		}
		title = trimmed;
		renameError = '';
		showRename = false;
	}

	let templateApplied = false;
	let isTemplate = $state(false);
	const TEMPLATE_DELAY_MS = 300;

	function applyRequestedTemplate() {
		const choice = parseTemplateParameter(page.url.searchParams.get('template'));
		if (templateApplied || !choice || !exporter || !session || !canEdit) return;
		templateApplied = true;
		const target = exporter;
		session.onSynced(() =>
			setTimeout(async () => {
				if (target.isEmpty()) {
					if (choice.kind === 'built-in') {
						target.importShapes(builtInTemplates.find((template) => template.id === choice.id)?.shapes ?? []);
					} else {
						const response = await fetch(`/api/drawings/${encodeURIComponent(choice.id)}/scene`);
						if (response.ok) target.importScene(await response.text());
					}
				}
				goto(`/drawing/${documentId}`, { replaceState: true, noScroll: true, keepFocus: true });
			}, TEMPLATE_DELAY_MS)
		);
	}

	async function loadTemplateState() {
		const response = await fetch(`/api/drawings/${documentId}/template`).catch(() => null);
		if (response?.ok) isTemplate = await response.json();
	}

	async function toggleTemplate() {
		const response = await fetch(`/api/drawings/${documentId}/template`, { method: isTemplate ? 'DELETE' : 'PUT' });
		if (response.ok) isTemplate = !isTemplate;
	}

	function saveOnceWhenReady() {
		applyRequestedTemplate();
		if (savedOnOpen || !exporter || !session || !canEdit) return;
		savedOnOpen = true;
		session.onSynced(() => setTimeout(saveCopies, FIRST_SAVE_DELAY_MS));
	}

	function download() {
		if (!exporter) return;
		const link = document.createElement('a');
		link.href = URL.createObjectURL(new Blob([exporter.sceneJson()], { type: 'application/json' }));
		link.download = `${title}.excalidraw`;
		link.click();
		URL.revokeObjectURL(link.href);
		showMenu = false;
	}

	async function importFile(event: Event) {
		const file = (event.currentTarget as HTMLInputElement).files?.[0];
		if (file && exporter) exporter.importScene(await file.text());
		showMenu = false;
	}

	function togglePng() {
		pngEnabled = !pngEnabled;
		session?.meta.set(PNG_ENABLED_KEY, pngEnabled);
		saveCopies();
	}

	onMount(() => {
		const drawing = new DrawingSession(documentId);
		session = drawing;
		recordOpened('document', documentId);
		let exportTimer: ReturnType<typeof setTimeout> | undefined;
		const stopListening = drawing.onLocalChange(() => {
			clearTimeout(exportTimer);
			exportTimer = setTimeout(saveCopies, EXPORT_DELAY_MS);
		});
		drawing.onSynced(() => (pngEnabled = drawing.meta.get(PNG_ENABLED_KEY) === true));
		fetch(`/api/docs/${documentId}`)
			.then((response) => response.json())
			.then((doc) => {
				if (doc?.language !== 'drawing') return goto(`/doc/${documentId}`, { replaceState: true });
				title = doc.title ?? title;
				role = doc.effective_role ?? 'viewer';
				useItemWorkspace(`/drawing/${documentId}`, doc, $userStore?.id);
				if (canEdit) drawing.onSynced(() => removeOldDriveCopies(drawing.meta));
				if (canEdit) loadTemplateState();
				saveOnceWhenReady();
			})
			.catch(() => {});
		return () => {
			clearTimeout(exportTimer);
			stopListening();
			drawing.destroy();
		};
	});
</script>

<svelte:head>
	<title>{title}</title>
</svelte:head>

<svelte:window onclick={() => (showMenu = false)} />

<div class="flex h-screen flex-col">
	<header class="flex items-center gap-3 border-b border-[var(--color-line)] bg-[var(--color-surface)] px-4 py-2">
		<a href="/drive" title="Back to the drive" aria-label="Back to the drive" class="rounded p-1.5 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]"><Icon icon="mdi:arrow-left" class="text-lg" /></a>
		<Icon icon="mdi:draw" class="text-xl text-orange-500" />
		<div class="min-w-0 flex-1">
			{#if isOwner}
				<button onclick={() => (showRename = true)} title="Rename" class="max-w-full truncate rounded px-1 font-semibold hover:bg-[var(--color-surface-sunken)]">{title}</button>
			{:else}
				<h1 class="truncate font-semibold">{title}</h1>
			{/if}
			{#if renameError}<p class="text-xs text-[var(--color-danger)]">{renameError}</p>{/if}
		</div>
		<CollaboratorAvatars />
		<NotificationsBell />
		{#if canEdit}
			<button onclick={() => (showShare = true)} class="rounded-md p-1.5 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]" title="Share" aria-label="Share"><Icon icon="mdi:share-variant-outline" class="text-lg" /></button>
		{/if}
		<div class="relative">
			<button onclick={(event) => { event.stopPropagation(); showMenu = !showMenu; }} class="rounded-md p-1.5 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]" aria-label="More" aria-haspopup="menu" aria-expanded={showMenu}><Icon icon="mdi:dots-vertical" class="text-lg" /></button>
			{#if showMenu}
				<div role="menu" class="absolute right-0 top-full z-40 mt-1 w-72 rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] py-1 text-sm shadow-lg">
					<button role="menuitem" onclick={download} class="flex w-full items-center gap-2 px-3 py-2 text-left hover:bg-[var(--color-surface-sunken)]"><Icon icon="mdi:download" /> Download .excalidraw</button>
					{#if canEdit}
						<button role="menuitem" onclick={() => { showMenu = false; showHistory = true; }} class="flex w-full items-center gap-2 px-3 py-2 text-left hover:bg-[var(--color-surface-sunken)]"><Icon icon="mdi:history" /> Version history</button>
						<button role="menuitem" onclick={(event) => { event.stopPropagation(); importInput?.click(); }} class="flex w-full items-center gap-2 px-3 py-2 text-left hover:bg-[var(--color-surface-sunken)]"><Icon icon="mdi:file-import-outline" /> Add from .excalidraw file</button>
						<button role="menuitem" onclick={(event) => { event.stopPropagation(); togglePng(); }} class="flex w-full items-center gap-2 px-3 py-2 text-left hover:bg-[var(--color-surface-sunken)]"><Icon icon={pngEnabled ? 'mdi:checkbox-marked' : 'mdi:checkbox-blank-outline'} /> Also keep a PNG version (for LaTeX)</button>
						<button role="menuitem" onclick={(event) => { event.stopPropagation(); toggleTemplate(); }} class="flex w-full items-center gap-2 px-3 py-2 text-left hover:bg-[var(--color-surface-sunken)]"><Icon icon={isTemplate ? 'mdi:checkbox-marked' : 'mdi:checkbox-blank-outline'} /> Use as template for new drawings</button>
					{/if}
					<p class="border-t border-[var(--color-line)] px-3 py-2 text-xs text-[var(--color-ink-muted)]">Use it in a document: <code class="font-mono">#image("{imageFileName(title, 'svg')}")</code></p>
				</div>
			{/if}
		</div>
		<input bind:this={importInput} type="file" accept=".excalidraw,.json" class="hidden" onchange={importFile} />
	</header>
	<main class="min-h-0 flex-1">
		{#if session}
			<ExcalidrawCanvas {session} {documentId} {canEdit} dark={$darkModeStore} onReady={(ready) => { exporter = ready; saveOnceWhenReady(); }} />
		{/if}
	</main>
	<DocFooter />
</div>

{#if showHistory}
	<DrawingHistoryDialog {documentId} {exporter} onclose={() => (showHistory = false)} />
{/if}

{#if showRename}
	<PromptModal title="Rename drawing" label="Title" value={title} confirmLabel="Rename" onsubmit={rename} onclose={() => (showRename = false)} />
{/if}

{#if showShare}
	<ShareModal itemId={documentId} kind="document" drawing onClose={() => (showShare = false)} />
{/if}
