<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import type { ExportFormat } from '#lib/ts/preview/typst-api';

	let { sourceLabel, showConversions = true, onPrint, onExport, onConvert }: {
		sourceLabel: string;
		showConversions?: boolean;
		onPrint: () => void;
		onExport: (format: ExportFormat | 'source') => void;
		onConvert: (format: string) => void;
	} = $props();

	const downloads: { format: ExportFormat; label: string; icon: string }[] = [
		{ format: 'pdf', label: '.pdf document', icon: 'mdi:file-pdf-box' },
		{ format: 'png', label: '.png image', icon: 'mdi:image' },
		{ format: 'svg', label: '.svg graphics', icon: 'mdi:svg' },
		{ format: 'html', label: '.html page', icon: 'mdi:language-html5' }
	];
	const conversions = [
		{ format: 'docx', label: 'Word (.docx)' },
		{ format: 'latex', label: 'LaTeX (.tex)' },
		{ format: 'markdown', label: 'Markdown (.md)' },
		{ format: 'html', label: 'HTML (.html)' }
	];
	const itemClass = 'w-full text-left px-4 py-1 text-sm text-[var(--theme-text)] hover:bg-[var(--theme-border)] flex items-center gap-1.5';
	const titleClass = 'px-4 py-1.5 text-xs font-semibold uppercase tracking-wider opacity-60';
</script>

<div class="h-px bg-[var(--theme-border)] my-1"></div>
<div class={titleClass}>Download</div>
<button onclick={onPrint} class={itemClass}><Icon icon="mdi:printer" /> Print</button>
<button onclick={() => onExport('source')} class={itemClass}><Icon icon="mdi:code-braces" /> {sourceLabel}</button>
{#each downloads as download (download.format)}
	<button onclick={() => onExport(download.format)} class={itemClass}><Icon icon={download.icon} /> {download.label}</button>
{/each}
{#if showConversions}
	<div class="h-px bg-[var(--theme-border)] my-1"></div>
	<div class={titleClass}>Export (Pandoc)</div>
	{#each conversions as conversion (conversion.format)}
		<button onclick={() => onConvert(conversion.format)} class={itemClass}>{conversion.label}</button>
	{/each}
{/if}
