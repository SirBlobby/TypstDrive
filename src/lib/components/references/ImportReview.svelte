<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import type { DiffEntry, ImportDiff, RemovedEntry } from '#lib/ts/integrations/references';

	let { diff, selectedNew = $bindable(), selectedChanged = $bindable(), selectedRemoved = $bindable() }: {
		diff: ImportDiff;
		selectedNew: Set<number>;
		selectedChanged: Set<number>;
		selectedRemoved: Set<string>;
	} = $props();

	let expanded = $state(new Set<number>());

	let indexed = $derived(diff.entries.map((entry, index) => ({ entry, index })));
	let newEntries = $derived(indexed.filter(({ entry }) => entry.status === 'new'));
	let changedEntries = $derived(indexed.filter(({ entry }) => entry.status === 'changed'));
	let unchangedCount = $derived(diff.entries.length - newEntries.length - changedEntries.length);

	function toggleIn<T>(set: Set<T>, value: T): Set<T> {
		const next = new Set(set);
		if (next.has(value)) next.delete(value);
		else next.add(value);
		return next;
	}

	function setAll<T>(values: T[], on: boolean): Set<T> {
		return on ? new Set(values) : new Set();
	}

	function toggleExpanded(index: number) {
		expanded = toggleIn(expanded, index);
	}
</script>

{#snippet sectionHeader(title: string, count: number, allOn: boolean, onToggle: (on: boolean) => void)}
	<div class="flex items-center justify-between pb-1 pt-3">
		<h3 class="text-xs font-semibold uppercase tracking-wide text-[var(--color-ink-muted)]">{title} ({count})</h3>
		<button onclick={() => onToggle(!allOn)} class="text-xs text-[var(--color-accent)] hover:underline">{allOn ? 'Select none' : 'Select all'}</button>
	</div>
{/snippet}

{#snippet entryRow(entry: DiffEntry, index: number, checked: boolean, onToggle: () => void)}
	<li class="border-b border-[var(--color-line)] py-1.5 last:border-b-0">
		<div class="flex items-start gap-2">
			<input type="checkbox" {checked} onchange={onToggle} aria-label="Import {entry.title}" class="mt-1 flex-shrink-0 accent-[var(--color-accent)]" />
			<div class="min-w-0 flex-1">
				<p class="truncate text-sm text-[var(--color-ink)]">{entry.title}</p>
				<p class="font-mono text-[11px] text-[var(--color-ink-muted)]">{entry.citation_key}</p>
			</div>
			{#if entry.changes.length}
				<button onclick={() => toggleExpanded(index)} class="flex flex-shrink-0 items-center gap-0.5 text-xs text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]">
					{entry.changes.length} {entry.changes.length === 1 ? 'field' : 'fields'}
					<Icon icon={expanded.has(index) ? 'mdi:chevron-up' : 'mdi:chevron-down'} />
				</button>
			{/if}
		</div>
		{#if expanded.has(index)}
			<table class="ml-6 mt-1.5 w-[calc(100%-1.5rem)] table-fixed text-xs">
				<thead>
					<tr class="text-left text-[var(--color-ink-muted)]">
						<th class="w-24 font-medium">Field</th>
						<th class="font-medium">In your library</th>
						<th class="font-medium">Incoming</th>
					</tr>
				</thead>
				<tbody>
					{#each entry.changes as change (change.field)}
						<tr class="align-top">
							<td class="py-0.5 text-[var(--color-ink-muted)]">{change.label}</td>
							<td class="break-words py-0.5 pr-2 text-[var(--color-danger)]">{change.library || '(empty)'}</td>
							<td class="break-words py-0.5 text-[var(--color-success)]">{change.incoming}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		{/if}
	</li>
{/snippet}

{#snippet removedRow(entry: RemovedEntry)}
	<li class="flex items-start gap-2 border-b border-[var(--color-line)] py-1.5 last:border-b-0">
		<input type="checkbox" checked={selectedRemoved.has(entry.item_id)} onchange={() => (selectedRemoved = toggleIn(selectedRemoved, entry.item_id))} aria-label="Remove {entry.title}" class="mt-1 flex-shrink-0 accent-[var(--color-danger)]" />
		<div class="min-w-0 flex-1">
			<p class="truncate text-sm text-[var(--color-ink)]">{entry.title}</p>
			<p class="font-mono text-[11px] text-[var(--color-ink-muted)]">{entry.citation_key}</p>
		</div>
	</li>
{/snippet}

<div class="max-h-[55vh] overflow-y-auto pr-1">
	{#if newEntries.length}
		{@render sectionHeader('New', newEntries.length, selectedNew.size === newEntries.length, (on) => (selectedNew = setAll(newEntries.map(({ index }) => index), on)))}
		<ul>
			{#each newEntries as { entry, index } (index)}
				{@render entryRow(entry, index, selectedNew.has(index), () => (selectedNew = toggleIn(selectedNew, index)))}
			{/each}
		</ul>
	{/if}
	{#if changedEntries.length}
		{@render sectionHeader('Changed', changedEntries.length, selectedChanged.size === changedEntries.length, (on) => (selectedChanged = setAll(changedEntries.map(({ index }) => index), on)))}
		<ul>
			{#each changedEntries as { entry, index } (index)}
				{@render entryRow(entry, index, selectedChanged.has(index), () => (selectedChanged = toggleIn(selectedChanged, index)))}
			{/each}
		</ul>
	{/if}
	{#if diff.removed.length}
		{@render sectionHeader('Removed in Zotero', diff.removed.length, selectedRemoved.size === diff.removed.length, (on) => (selectedRemoved = setAll(diff.removed.map((entry) => entry.item_id), on)))}
		<p class="pb-1 text-xs text-[var(--color-ink-muted)]">These are in your library from this Zotero library but no longer in Zotero. Tick the ones to remove here too.</p>
		<ul>
			{#each diff.removed as entry (entry.item_id)}
				{@render removedRow(entry)}
			{/each}
		</ul>
	{/if}
	{#if unchangedCount}
		<p class="pt-3 text-xs text-[var(--color-ink-muted)]">{unchangedCount} {unchangedCount === 1 ? 'reference is' : 'references are'} already in your library and unchanged.</p>
	{/if}
	{#if !newEntries.length && !changedEntries.length && !diff.removed.length}
		<p class="py-6 text-center text-sm text-[var(--color-ink-muted)]">Your library is already up to date.</p>
	{/if}
</div>
