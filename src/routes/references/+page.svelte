<script lang="ts">
	import { onMount } from 'svelte';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import { brandingStore } from '#lib/ts/themes/branding';
	import Navbar from '#lib/components/drive/Navbar.svelte';
	import DriveSidebar from '#lib/components/drive/DriveSidebar.svelte';
	import ConfirmModal from '#lib/components/ConfirmModal.svelte';
	import PromptModal from '#lib/components/PromptModal.svelte';
	import LibraryNav from '#lib/components/references/LibraryNav.svelte';
	import ReferenceList from '#lib/components/references/ReferenceList.svelte';
	import ReferenceEditor from '#lib/components/references/ReferenceEditor.svelte';
	import LookupDialog from '#lib/components/references/LookupDialog.svelte';
	import ImportDialog from '#lib/components/references/ImportDialog.svelte';
	import { primaryButtonClass, secondaryButtonClass } from '#lib/ts/ui/settings';
	import {
		createCollection,
		deleteCollection,
		exportUrl,
		fetchLibraries,
		fetchLibrary,
		matchesQuery,
		PERSONAL_LIBRARY,
		removeReferences,
		renameCollection,
		setCollectionMembership,
		type LibraryView,
		type ReferenceCollection,
		type ReferenceItem,
		type ReferenceLibrary
	} from '#lib/ts/integrations/references';

	type Dialog =
		| { kind: 'edit'; item: ReferenceItem | null }
		| { kind: 'lookup' }
		| { kind: 'import' }
		| { kind: 'new-collection' }
		| { kind: 'rename-collection'; collection: ReferenceCollection }
		| { kind: 'delete-collection'; collection: ReferenceCollection }
		| { kind: 'delete-items' }
		| null;

	let libraries = $state<ReferenceLibrary[]>([]);
	let library = $state(PERSONAL_LIBRARY);
	let view = $state<LibraryView | null>(null);
	let collection = $state<string | null>(null);
	let query = $state('');
	let selected = $state(new Set<string>());
	let dialog = $state<Dialog>(null);
	let addMenuOpen = $state(false);
	let error = $state('');

	let canEdit = $derived(view?.can_edit ?? false);
	let inCollection = $derived((view?.items ?? []).filter((item) => collection === null || item.collections.includes(collection)));
	let shown = $derived(inCollection.filter((item) => matchesQuery(item, query)));
	let counts = $derived.by(() => {
		const result: Record<string, number> = { all: view?.items.length ?? 0 };
		for (const item of view?.items ?? []) for (const id of item.collections) result[id] = (result[id] ?? 0) + 1;
		return result;
	});
	let selectedIds = $derived([...selected]);
	let libraryName = $derived(libraries.find((entry) => entry.id === library)?.name ?? 'References');

	async function load() {
		error = '';
		try {
			view = await fetchLibrary(library);
			if (collection && !view.collections.some((entry) => entry.id === collection)) collection = null;
			selected = new Set([...selected].filter((id) => view!.items.some((item) => item.id === id)));
		} catch (err) {
			error = (err as Error).message;
		}
	}

	async function run(action: () => Promise<unknown>) {
		error = '';
		try {
			await action();
		} catch (err) {
			error = (err as Error).message;
		}
		await load();
	}

	function selectLibrary(id: string) {
		library = id;
		collection = null;
		selected = new Set();
		view = null;
		load();
	}

	function addToCollection(collectionId: string) {
		if (collectionId) run(() => setCollectionMembership(library, collectionId, selectedIds, true));
	}

	function copyKeys() {
		const keys = (view?.items ?? []).filter((item) => selected.has(item.id)).map((item) => item.citation_key);
		navigator.clipboard?.writeText(keys.join(', '));
	}

	onMount(async () => {
		libraries = await fetchLibraries().catch(() => []);
		await load();
	});
</script>

<svelte:head>
	<title>References - {$brandingStore.site_name}</title>
</svelte:head>

<svelte:window onclick={() => (addMenuOpen = false)} />

<div class="flex h-screen flex-col">
	<Navbar />
	<div class="flex min-h-0 flex-1">
		<DriveSidebar activeView="references" />
		<LibraryNav
			{libraries}
			{library}
			collections={view?.collections ?? []}
			{collection}
			{counts}
			{canEdit}
			onSelectLibrary={selectLibrary}
			onSelectCollection={(id) => { collection = id; selected = new Set(); }}
			onCreateCollection={() => (dialog = { kind: 'new-collection' })}
			onRenameCollection={(entry) => (dialog = { kind: 'rename-collection', collection: entry })}
			onDeleteCollection={(entry) => (dialog = { kind: 'delete-collection', collection: entry })}
		/>
		<main class="flex min-w-0 flex-1 flex-col">
			<header class="flex flex-wrap items-center gap-3 border-b border-[var(--color-line)] px-6 py-4">
				<div class="min-w-0 flex-1">
					<h1 class="truncate text-xl font-bold text-[var(--color-ink)]">{libraryName}</h1>
					<p class="text-xs text-[var(--color-ink-muted)]">Keep references here and sync them into any document or project from Insert, Citation.</p>
				</div>
				<div class="relative">
					<Icon icon="mdi:magnify" class="absolute left-3 top-1/2 -translate-y-1/2 text-[var(--color-ink-muted)]" />
					<input type="search" bind:value={query} placeholder="Search title, author, year, key" aria-label="Search references" class="w-64 rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] py-2 pl-9 pr-3 text-sm focus:border-[var(--color-accent)] focus:outline-none" />
				</div>
				<a href={exportUrl(library, 'bibtex', collection)} class={secondaryButtonClass} download>
					<Icon icon="mdi:download" /> Export .bib
				</a>
				{#if canEdit}
					<div class="relative">
						<button onclick={(event) => { event.stopPropagation(); addMenuOpen = !addMenuOpen; }} class={primaryButtonClass} aria-haspopup="menu" aria-expanded={addMenuOpen}>
							<Icon icon="mdi:plus" /> Add <Icon icon="mdi:chevron-down" />
						</button>
						{#if addMenuOpen}
							<div role="menu" class="absolute right-0 top-full z-30 mt-1 w-56 rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] py-1 shadow-lg">
								<button role="menuitem" onclick={() => (dialog = { kind: 'lookup' })} class="flex w-full items-center gap-2 px-3 py-2 text-left text-sm hover:bg-[var(--color-surface-sunken)]"><Icon icon="mdi:magnify" /> By DOI, arXiv or PubMed</button>
								<button role="menuitem" onclick={() => (dialog = { kind: 'edit', item: null })} class="flex w-full items-center gap-2 px-3 py-2 text-left text-sm hover:bg-[var(--color-surface-sunken)]"><Icon icon="mdi:pencil-outline" /> Enter by hand</button>
								<button role="menuitem" onclick={() => (dialog = { kind: 'import' })} class="flex w-full items-center gap-2 px-3 py-2 text-left text-sm hover:bg-[var(--color-surface-sunken)]"><Icon icon="mdi:tray-arrow-down" /> Import file or Zotero</button>
							</div>
						{/if}
					</div>
				{/if}
			</header>

			{#if selected.size && canEdit}
				<div class="flex flex-wrap items-center gap-2 border-b border-[var(--color-line)] bg-[var(--color-surface-muted)] px-6 py-2 text-sm">
					<span class="font-medium">{selected.size} selected</span>
					{#if view?.collections.length}
						<select onchange={(event) => { addToCollection(event.currentTarget.value); event.currentTarget.value = ''; }} aria-label="Add to collection" class="rounded border border-[var(--color-line)] bg-[var(--color-surface)] px-2 py-1 text-sm">
							<option value="">Add to collection...</option>
							{#each view.collections as entry (entry.id)}
								<option value={entry.id}>{entry.name}</option>
							{/each}
						</select>
					{/if}
					{#if collection}
						<button onclick={() => run(() => setCollectionMembership(library, collection!, selectedIds, false))} class="rounded px-2 py-1 hover:bg-[var(--color-surface-sunken)]">Remove from collection</button>
					{/if}
					<button onclick={copyKeys} class="rounded px-2 py-1 hover:bg-[var(--color-surface-sunken)]">Copy keys</button>
					<button onclick={() => (dialog = { kind: 'delete-items' })} class="rounded px-2 py-1 text-[var(--color-danger)] hover:bg-[var(--color-surface-sunken)]">Delete</button>
					<button onclick={() => (selected = new Set())} class="ml-auto rounded px-2 py-1 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">Clear selection</button>
				</div>
			{/if}

			{#if error}
				<p class="px-6 py-2 text-sm text-[var(--color-danger)]" role="alert">{error}</p>
			{/if}

			<div class="min-h-0 flex-1 overflow-y-auto">
				{#if !view}
					<div class="flex min-h-[40vh] items-center justify-center text-[var(--color-ink-muted)]"><Icon icon="mdi:loading" class="animate-spin text-3xl" /></div>
				{:else if view.items.length === 0}
					<div class="flex min-h-[50vh] flex-col items-center justify-center px-6 text-center">
						<Icon icon="ph:quotes" class="mb-4 text-5xl text-[var(--color-ink-muted)]" />
						<h2 class="mb-1 text-lg font-semibold">No references yet</h2>
						<p class="max-w-sm text-sm text-[var(--color-ink-muted)]">Add one by DOI, arXiv or PubMed, type one in, or import a BibTeX, RIS or CSL JSON file or your Zotero library.</p>
					</div>
				{:else if shown.length === 0}
					<p class="py-12 text-center text-sm text-[var(--color-ink-muted)]">No references match.</p>
				{:else}
					<ReferenceList items={shown} bind:selected {canEdit} onOpen={(item) => (dialog = { kind: 'edit', item })} />
				{/if}
			</div>
		</main>
	</div>
</div>

{#if dialog?.kind === 'edit'}
	<ReferenceEditor {library} item={dialog.item} collectionId={collection} onSaved={load} onclose={() => (dialog = null)} />
{:else if dialog?.kind === 'lookup'}
	<LookupDialog {library} collectionId={collection} onAdded={load} onclose={() => (dialog = null)} />
{:else if dialog?.kind === 'import'}
	<ImportDialog {library} collections={view?.collections ?? []} onImported={load} onclose={() => (dialog = null)} />
{:else if dialog?.kind === 'new-collection'}
	<PromptModal title="New collection" label="Name" onsubmit={(name) => { dialog = null; run(() => createCollection(library, name)); }} onclose={() => (dialog = null)} />
{:else if dialog?.kind === 'rename-collection'}
	{@const target = dialog.collection}
	<PromptModal title="Rename collection" label="Name" value={target.name} confirmLabel="Rename" onsubmit={(name) => { dialog = null; run(() => renameCollection(library, target.id, name)); }} onclose={() => (dialog = null)} />
{:else if dialog?.kind === 'delete-collection'}
	{@const target = dialog.collection}
	<ConfirmModal title="Delete {target.name}?" message="The references stay in the library. Files synced from this collection stop updating." onconfirm={() => { dialog = null; run(() => deleteCollection(library, target.id)); }} onclose={() => (dialog = null)} />
{:else if dialog?.kind === 'delete-items'}
	<ConfirmModal
		title="Delete {selected.size} {selected.size === 1 ? 'reference' : 'references'}?"
		message="They are removed from this library and from files synced from it on the next refresh."
		onconfirm={() => { dialog = null; const ids = selectedIds; selected = new Set(); run(() => removeReferences(library, ids)); }}
		onclose={() => (dialog = null)}
	/>
{/if}
