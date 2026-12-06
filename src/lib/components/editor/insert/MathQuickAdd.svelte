<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import { editorViewStore } from '#lib/ts/store';
	import { insertMathTemplate, mathTemplates, type MathTemplate, type QuickAddLanguage } from '#lib/ts/editor/quick-add/math-templates';
	import { blocksFor, insertSizedBlock, type SizedBlock } from '#lib/ts/editor/quick-add/sized-blocks';

	let { language }: { language: QuickAddLanguage } = $props();

	let position = $state<{ top: number; left: number } | null>(null);
	let sizedBlocks = $derived(blocksFor(language).filter((block) => block.inMathPanel));
	let chosenId = $state('matrix');
	let rows = $state(2);
	let columns = $state(2);
	let chosen = $derived(sizedBlocks.find((block) => block.id === chosenId) ?? sizedBlocks[0]);

	function toggle(event: MouseEvent) {
		event.stopPropagation();
		if (position) {
			position = null;
			return;
		}
		const bounds = (event.currentTarget as HTMLElement).getBoundingClientRect();
		position = { top: bounds.bottom + 4, left: Math.max(8, Math.min(bounds.left, window.innerWidth - 336)) };
	}

	function choose(block: SizedBlock) {
		chosenId = block.id;
		rows = block.defaultSize.rows;
		columns = block.defaultSize.columns;
	}

	function insertTemplate(template: MathTemplate) {
		position = null;
		if ($editorViewStore) insertMathTemplate($editorViewStore, template, language);
	}

	function insertSized(event: SubmitEvent) {
		event.preventDefault();
		position = null;
		if ($editorViewStore && chosen) insertSizedBlock($editorViewStore, chosen, { rows, columns }, language);
	}

	function handleKeydown(event: KeyboardEvent) {
		if (event.key === 'Escape') position = null;
	}
</script>

<svelte:window onclick={() => (position = null)} onkeydown={handleKeydown} />

<button
	onclick={toggle}
	title="Math quick add"
	aria-label="Math quick add"
	aria-haspopup="menu"
	aria-expanded={!!position}
	class="flex items-center gap-0.5 p-1.5 text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)] rounded transition-colors"
>
	<Icon icon="mdi:function-variant" class="text-lg" />
	<Icon icon="mdi:chevron-down" class="text-xs" />
</button>

{#if position}
	<div
		role="menu"
		tabindex="-1"
		onclick={(event) => event.stopPropagation()}
		onkeydown={(event) => event.stopPropagation()}
		class="fixed z-[100] w-80 rounded-lg border border-[var(--theme-border)] bg-[var(--theme-bg)] p-2 shadow-xl"
		style="top: {position.top}px; left: {position.left}px;"
	>
		<p class="px-1 pb-1 text-[11px] font-semibold uppercase tracking-wide text-[var(--color-ink-muted)]">Math</p>
		<div class="grid grid-cols-5 gap-1">
			{#each mathTemplates as template (template.id)}
				<button
					role="menuitem"
					title={template.label}
					aria-label={template.label}
					onclick={() => insertTemplate(template)}
					class="flex h-10 items-center justify-center rounded-md border border-[var(--color-line)] font-serif text-sm text-[var(--theme-text)] hover:border-[var(--color-accent)] hover:bg-[var(--color-accent-soft)]"
				>
					{template.preview}
				</button>
			{/each}
		</div>

		<form onsubmit={insertSized} class="mt-2 border-t border-[var(--color-line)] pt-2">
			<p class="px-1 pb-1 text-[11px] font-semibold uppercase tracking-wide text-[var(--color-ink-muted)]">With a size</p>
			<div class="flex flex-wrap gap-1">
				{#each sizedBlocks as block (block.id)}
					<button
						type="button"
						onclick={() => choose(block)}
						class="flex items-center gap-1 rounded-md px-2 py-1 text-xs {chosen?.id === block.id ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : 'text-[var(--theme-text)] hover:bg-[var(--theme-border)]'}"
					>
						<Icon icon={block.icon} class="text-sm" />
						{block.label}
					</button>
				{/each}
			</div>
			{#if chosen}
				<div class="mt-2 flex items-end gap-2">
					<label class="flex flex-col gap-0.5 text-[11px] text-[var(--color-ink-muted)]">
						{chosen.twoDimensional ? 'Rows' : chosen.id === 'aligned' ? 'Lines' : chosen.id === 'cases' ? 'Cases' : 'Entries'}
						<input type="number" min="1" max={chosen.maxRows} bind:value={rows} class="w-16 rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-2 py-1 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none" />
					</label>
					{#if chosen.twoDimensional}
						<span class="pb-1.5 text-sm text-[var(--color-ink-muted)]">×</span>
						<label class="flex flex-col gap-0.5 text-[11px] text-[var(--color-ink-muted)]">
							Columns
							<input type="number" min="1" max={chosen.maxColumns} bind:value={columns} class="w-16 rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-2 py-1 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none" />
						</label>
					{/if}
					<button type="submit" class="ml-auto rounded-md bg-[var(--color-accent)] px-3 py-1.5 text-xs font-semibold text-white hover:opacity-90">Insert</button>
				</div>
			{/if}
			<p class="mt-2 px-1 text-[11px] text-[var(--color-ink-muted)]">Tip: type <code>/matrix 3x3</code> or <code>/table 4x5</code> in the editor.</p>
		</form>
	</div>
{/if}
