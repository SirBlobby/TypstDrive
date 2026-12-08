<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import HeaderIconButton from './HeaderIconButton.svelte';
	import { exportFormatsFor, type ExportFormat as RenderedFormat } from '#lib/ts/preview/typst-api';
	import { lastExportFormat, rememberExportFormat } from '#lib/ts/preview/export-presets';

	type ExportFormat = RenderedFormat | 'source';

	let { sourceLabel, onexport, onprint, isLatex = false, itemKey = '' }: {
		sourceLabel: string;
		isLatex?: boolean;
		itemKey?: string;
		onexport: (format: ExportFormat) => void;
		onprint: () => void;
	} = $props();

	let open = $state(false);
	let container = $state<HTMLDivElement | null>(null);
	let lastFormat = $state<string | null>(null);

	let formats = $derived.by((): { format: ExportFormat; label: string; icon: string; color: string }[] => {
		const rendered = exportFormatsFor(isLatex);
		return [rendered[0], { format: 'source', label: '', icon: 'mdi:code-braces', color: 'text-purple-500' }, ...rendered.slice(1)];
	});

	let lastOption = $derived(formats.find((option) => option.format === lastFormat) ?? null);

	$effect(() => {
		if (open) lastFormat = itemKey ? lastExportFormat(itemKey) : null;
	});

	function exportAs(format: ExportFormat) {
		if (itemKey) rememberExportFormat(itemKey, format);
		onexport(format);
	}

	function optionLabel(option: { format: ExportFormat; label: string }) {
		return option.format === 'source' ? sourceLabel : option.label;
	}

	const itemClass = 'w-full text-left px-4 py-1.5 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)] flex items-center gap-2';

	function run(action: () => void) {
		open = false;
		action();
	}

	function handleWindowClick(event: MouseEvent) {
		if (container && !container.contains(event.target as Node)) open = false;
	}
</script>

<svelte:window onclick={handleWindowClick} />

<div class="relative" bind:this={container}>
	<HeaderIconButton icon="mdi:export-variant" label="Print or export" variant="accent" chevron expanded={open} onclick={() => (open = !open)} />
	{#if open}
		<div class="absolute right-0 top-full mt-1 w-56 bg-[var(--theme-bg)] rounded-xl shadow-xl border border-[var(--theme-border)] py-1 z-[100]" role="menu">
			{#if lastOption}
				{@const repeated = lastOption}
				<button role="menuitem" onclick={() => run(() => exportAs(repeated.format))} class="{itemClass} font-medium">
					<Icon icon="mdi:history" class="text-base text-[var(--color-accent)]" /> Export again as {optionLabel(repeated)}
				</button>
				<div class="h-px bg-[var(--theme-border)] my-1"></div>
			{/if}
			<button role="menuitem" onclick={() => run(onprint)} class={itemClass}>
				<Icon icon="mdi:printer" class="text-base text-[var(--color-ink-muted)]" /> Print
			</button>
			<div class="h-px bg-[var(--theme-border)] my-1"></div>
			{#each formats as option (option.format)}
				<button role="menuitem" onclick={() => run(() => exportAs(option.format))} class={itemClass}>
					<Icon icon={option.icon} class="text-base {option.color}" />
					{optionLabel(option)}
				</button>
			{/each}
		</div>
	{/if}
</div>
