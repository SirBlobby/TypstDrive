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
	let panelHeight = $state(200);
	let dragging = false;

	$effect(() => {
		void filePath;
		void text;
		refresh();
		text.observe(refresh);
		return () => text.unobserve(refresh);
	});

	function refresh() {
		entries = parseOutline(text.toString(), filePath);
	}

	function jump(entry: OutlineEntry) {
		const view = $editorViewStore;
		if (view) revealOffset(view, entry.offset);
	}

	function startResize(event: MouseEvent) {
		event.preventDefault();
		dragging = true;
		const startY = event.clientY;
		const startHeight = panelHeight;

		function onMove(e: MouseEvent) {
			// dragging up increases height
			panelHeight = Math.max(80, Math.min(600, startHeight - (e.clientY - startY)));
		}
		function onUp() {
			dragging = false;
			window.removeEventListener('mousemove', onMove);
			window.removeEventListener('mouseup', onUp);
		}
		window.addEventListener('mousemove', onMove);
		window.addEventListener('mouseup', onUp);
	}

	function levelLabel(depth: number, filePath: string): string {
		if (filePath.endsWith('.md')) return `H${depth}`;
		if (filePath.endsWith('.tex')) {
			const labels = ['', 'Chapter', 'Section', 'Sub', 'Sub²', 'Sub³'];
			return labels[depth] ?? `L${depth}`;
		}
		return '='.repeat(depth);
	}

	const INDENT = 0.75;
</script>

<div class="flex flex-col border-t border-[var(--color-line)] bg-[var(--color-surface)] flex-shrink-0">
	<!-- resize handle -->
	{#if !collapsed}
		<button
			type="button"
			aria-label="Resize outline panel"
			class="h-1.5 w-full cursor-ns-resize bg-transparent hover:bg-[var(--color-accent)]/30 transition-colors flex-shrink-0 focus:outline-none"
			onmousedown={startResize}
		></button>
	{/if}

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
		<div class="overflow-y-auto py-1" style="height: {panelHeight}px">
			{#if entries.length === 0}
				<p class="px-3 py-2 text-xs text-[var(--color-ink-muted)]">No headings found.</p>
			{:else}
				{#each entries as entry (entry.offset)}
					<button
						onclick={() => jump(entry)}
						title={entry.title}
						class="w-full text-left flex items-center gap-1.5 py-1 pr-2 text-sm text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-muted)] hover:text-[var(--color-ink)]"
						style="padding-left: {0.5 + (entry.depth - 1) * INDENT}rem"
					>
						<span class="text-[9px] font-semibold uppercase tracking-wide opacity-50 w-5 flex-shrink-0 text-right">{levelLabel(entry.depth, filePath)}</span>
						<span class="truncate">{entry.title}</span>
					</button>
				{/each}
			{/if}
		</div>
	{/if}
</div>
