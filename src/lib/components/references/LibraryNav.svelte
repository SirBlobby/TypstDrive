<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import type { ReferenceCollection, ReferenceLibrary } from '#lib/ts/integrations/references';

	let { libraries, library, collections, collection, counts, canEdit, onSelectLibrary, onSelectCollection, onCreateCollection, onRenameCollection, onDeleteCollection }: {
		libraries: ReferenceLibrary[];
		library: string;
		collections: ReferenceCollection[];
		collection: string | null;
		counts: Record<string, number>;
		canEdit: boolean;
		onSelectLibrary: (id: string) => void;
		onSelectCollection: (id: string | null) => void;
		onCreateCollection: () => void;
		onRenameCollection: (collection: ReferenceCollection) => void;
		onDeleteCollection: (collection: ReferenceCollection) => void;
	} = $props();

	function itemClass(active: boolean) {
		return active ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)] font-medium' : 'text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)]';
	}
</script>

<nav class="flex w-56 flex-shrink-0 flex-col gap-4 overflow-y-auto border-r border-[var(--color-line)] p-3" aria-label="Reference libraries">
	<div class="space-y-0.5">
		<p class="px-2 pb-1 text-[11px] font-semibold uppercase tracking-wide text-[var(--color-ink-muted)]">Libraries</p>
		{#each libraries as entry (entry.id)}
			<button onclick={() => onSelectLibrary(entry.id)} class="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-sm {itemClass(entry.id === library)}">
				<Icon icon={entry.is_team ? 'mdi:account-group-outline' : 'mdi:bookshelf'} class="flex-shrink-0" />
				<span class="truncate">{entry.name}</span>
			</button>
		{/each}
	</div>

	<div class="space-y-0.5">
		<div class="flex items-center justify-between px-2 pb-1">
			<p class="text-[11px] font-semibold uppercase tracking-wide text-[var(--color-ink-muted)]">Collections</p>
			{#if canEdit}
				<button onclick={onCreateCollection} title="New collection" aria-label="New collection" class="rounded p-0.5 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">
					<Icon icon="mdi:plus" />
				</button>
			{/if}
		</div>
		<button onclick={() => onSelectCollection(null)} class="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-sm {itemClass(collection === null)}">
			<Icon icon="mdi:format-list-bulleted" class="flex-shrink-0" />
			<span class="flex-1 truncate">All references</span>
			<span class="text-xs tabular-nums text-[var(--color-ink-muted)]">{counts.all ?? 0}</span>
		</button>
		{#each collections as entry (entry.id)}
			<div class="group flex items-center rounded-md {itemClass(entry.id === collection)}">
				<button onclick={() => onSelectCollection(entry.id)} class="flex min-w-0 flex-1 items-center gap-2 px-2 py-1.5 text-left text-sm">
					<Icon icon="mdi:folder-outline" class="flex-shrink-0" />
					<span class="flex-1 truncate">{entry.name}</span>
					<span class="text-xs tabular-nums text-[var(--color-ink-muted)]">{counts[entry.id] ?? 0}</span>
				</button>
				{#if canEdit}
					<button onclick={() => onRenameCollection(entry)} title="Rename {entry.name}" aria-label="Rename {entry.name}" class="hidden rounded p-1 text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] group-hover:block group-focus-within:block">
						<Icon icon="mdi:pencil-outline" class="text-sm" />
					</button>
					<button onclick={() => onDeleteCollection(entry)} title="Delete {entry.name}" aria-label="Delete {entry.name}" class="mr-1 hidden rounded p-1 text-[var(--color-ink-muted)] hover:text-[var(--color-danger)] group-hover:block group-focus-within:block">
						<Icon icon="mdi:trash-can-outline" class="text-sm" />
					</button>
				{/if}
			</div>
		{/each}
	</div>
</nav>
