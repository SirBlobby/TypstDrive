<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import type * as Y from 'yjs';
	import { hasOutline, parseOutline, type OutlineEntry } from '#lib/ts/editor/outline';
	import { outlineVisibleStore } from '#lib/ts/store';

	let { text, filePath, onJump }: {
		text: Y.Text | null;
		filePath: string;
		onJump: (offset: number) => void;
	} = $props();

	const REFRESH_DELAY_MS = 200;
	const INDENT_REM = 0.75;
	const LATEX_LEVELS = ['', 'Chapter', 'Section', 'Sub', 'Sub²'];

	let entries = $state<OutlineEntry[]>([]);
	let supported = $derived(hasOutline(filePath));
	let topDepth = $derived(Math.min(...entries.map((entry) => entry.depth)));

	$effect(() => {
		const source = text;
		const path = filePath;
		if (!source) {
			entries = [];
			return;
		}
		const refresh = () => (entries = parseOutline(source.toString(), path));
		refresh();
		let refreshTimer: ReturnType<typeof setTimeout> | undefined;
		const scheduleRefresh = () => {
			clearTimeout(refreshTimer);
			refreshTimer = setTimeout(refresh, REFRESH_DELAY_MS);
		};
		source.observe(scheduleRefresh);
		return () => {
			clearTimeout(refreshTimer);
			source.unobserve(scheduleRefresh);
		};
	});

	function levelLabel(depth: number): string {
		const lower = filePath.toLowerCase();
		if (lower.endsWith('.md') || lower.endsWith('.markdown')) return `H${depth}`;
		if (lower.endsWith('.tex')) return LATEX_LEVELS[depth] ?? `L${depth}`;
		return '='.repeat(depth);
	}
</script>

<aside class="w-56 flex-shrink-0 hidden md:flex flex-col h-full overflow-hidden border-r border-[var(--color-line)] bg-[var(--color-surface)]" aria-label="Outline">
	<div class="flex items-center justify-between px-3 py-2 border-b border-[var(--color-line)]">
		<span class="text-xs font-semibold uppercase tracking-wide text-[var(--color-ink-muted)]">Outline</span>
		<button
			onclick={() => outlineVisibleStore.set(false)}
			title="Hide outline"
			aria-label="Hide outline"
			class="p-1 rounded hover:bg-[var(--color-surface-sunken)] text-[var(--color-ink-muted)]"
		>
			<Icon icon="mdi:chevron-left" class="text-lg" />
		</button>
	</div>

	<div class="flex-1 min-h-0 overflow-y-auto py-1">
		{#if !supported}
			<p class="px-3 py-2 text-xs text-[var(--color-ink-muted)]">Open a Typst, LaTeX or Markdown file to see its outline.</p>
		{:else if entries.length === 0}
			<p class="px-3 py-2 text-xs text-[var(--color-ink-muted)]">No headings found.</p>
		{:else}
			{#each entries as entry (entry.offset)}
				<button
					onclick={() => onJump(entry.offset)}
					title={entry.title}
					class="w-full text-left flex items-center gap-1.5 py-1 pr-2 text-sm text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-muted)] hover:text-[var(--color-ink)]"
					style="padding-left: {0.5 + (entry.depth - topDepth) * INDENT_REM}rem"
				>
					<span class="text-[9px] font-semibold uppercase tracking-wide opacity-50 w-5 flex-shrink-0 text-right">{levelLabel(entry.depth)}</span>
					<span class="truncate">{entry.title}</span>
				</button>
			{/each}
		{/if}
	</div>
</aside>
