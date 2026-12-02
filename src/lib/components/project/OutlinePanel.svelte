<script lang="ts">
	import { onDestroy } from 'svelte';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import type * as Y from 'yjs';
	import { parseOutline, type OutlineEntry } from '#lib/ts/editor/outline';
	import { editorViewStore } from '#lib/ts/store';
	import { revealOffset } from '#lib/ts/editor/preview-sync';

	let { text, filePath, collapsed = $bindable(false) }: {
		text: Y.Text;
		filePath: string;
		collapsed?: boolean;
	} = $props();

	let entries = $state<OutlineEntry[]>([]);

	function refresh() {
		entries = parseOutline(text.toString(), filePath);
	}

	$effect(() => {
		void filePath;
		void text;
		refresh();
		text.observe(refresh);
		return () => text.unobserve(refresh);
	});

	function jump(entry: OutlineEntry) {
		const view = $editorViewStore;
		if (view) revealOffset(view, entry.offset);
	}

	const INDENT = 0.75;
</script>

<div class="flex flex-col border-t border-[var(--color-line)] bg-[var(--color-surface)]">
	<div class="flex items-center justify-between px-3 py-2 border-b border-[var(--color-line)]">
		<span class="text-xs font-semibold uppercase tracking-wide text-[var(--color-ink-muted)]">Outline</span>
		<button
			onclick={() => (collapsed = !collapsed)}
			title={collapsed ? 'Expand outline' : 'Collapse outline'}
			aria-label={collapsed ? 'Expand outline' : 'Collapse outline'}
			class="p-1 rounded hover:bg-[var(--color-surface-sunken)] text-[var(--color-ink-muted)]"
		>
			<Icon icon={collapsed ? 'mdi:chevron-down' : 'mdi:chevron-up'} class="text-lg" />
		</button>
	</div>

	{#if !collapsed}
		<div class="overflow-y-auto py-1" style="max-height: 40vh">
			{#if entries.length === 0}
				<p class="px-3 py-2 text-xs text-[var(--color-ink-muted)]">No headings found.</p>
			{:else}
				{#each entries as entry (entry.offset)}
					<button
						onclick={() => jump(entry)}
						title={entry.title}
						class="w-full text-left truncate py-1 pr-2 text-sm text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-muted)] hover:text-[var(--color-ink)]"
						style="padding-left: {0.5 + (entry.depth - 1) * INDENT}rem"
					>
						{entry.title}
					</button>
				{/each}
			{/if}
		</div>
	{/if}
</div>
