<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import { referenceAuthors, referenceTitle, referenceVenue, referenceYear, type ReferenceItem } from '#lib/ts/integrations/references';

	let { items, selected = $bindable(), canEdit, onOpen }: {
		items: ReferenceItem[];
		selected: Set<string>;
		canEdit: boolean;
		onOpen: (item: ReferenceItem) => void;
	} = $props();

	let allSelected = $derived(items.length > 0 && items.every((item) => selected.has(item.id)));

	function toggle(id: string) {
		const next = new Set(selected);
		if (next.has(id)) next.delete(id);
		else next.add(id);
		selected = next;
	}

	function toggleAll() {
		selected = allSelected ? new Set() : new Set(items.map((item) => item.id));
	}
</script>

<table class="w-full table-fixed text-sm">
	<thead class="sticky top-0 bg-[var(--color-surface)] text-left text-xs text-[var(--color-ink-muted)]">
		<tr class="border-b border-[var(--color-line)]">
			{#if canEdit}
				<th class="w-9 py-2 pl-3"><input type="checkbox" checked={allSelected} onchange={toggleAll} aria-label="Select all references" class="accent-[var(--color-accent)]" /></th>
			{/if}
			<th class="py-2 pl-2 font-medium">Title</th>
			<th class="hidden w-16 py-2 font-medium md:table-cell">Year</th>
			<th class="hidden w-48 py-2 font-medium lg:table-cell">Published in</th>
			<th class="w-40 py-2 pr-3 font-medium">Key</th>
		</tr>
	</thead>
	<tbody>
		{#each items as item (item.id)}
			<tr class="cursor-pointer border-b border-[var(--color-line)] hover:bg-[var(--color-surface-muted)] {selected.has(item.id) ? 'bg-[var(--color-accent-soft)]' : ''}" onclick={() => onOpen(item)}>
				{#if canEdit}
					<td class="py-2 pl-3" onclick={(event) => event.stopPropagation()}>
						<input type="checkbox" checked={selected.has(item.id)} onchange={() => toggle(item.id)} aria-label="Select {referenceTitle(item)}" class="accent-[var(--color-accent)]" />
					</td>
				{/if}
				<td class="py-2 pl-2">
					<p class="flex items-center gap-1.5 truncate text-[var(--color-ink)]">
						{#if item.zotero_key}<Icon icon="simple-icons:zotero" class="flex-shrink-0 text-xs text-[#cc2936]" aria-label="From Zotero" />{/if}
						<span class="truncate">{referenceTitle(item)}</span>
					</p>
					<p class="truncate text-xs text-[var(--color-ink-muted)]">{referenceAuthors(item.csl)}</p>
				</td>
				<td class="hidden py-2 tabular-nums text-[var(--color-ink-muted)] md:table-cell">{referenceYear(item.csl)}</td>
				<td class="hidden truncate py-2 pr-2 text-[var(--color-ink-muted)] lg:table-cell">{referenceVenue(item.csl)}</td>
				<td class="truncate py-2 pr-3 font-mono text-xs text-[var(--color-ink-muted)]">{item.citation_key}</td>
			</tr>
		{/each}
	</tbody>
</table>
