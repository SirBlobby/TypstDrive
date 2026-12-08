<script lang="ts">
	import type { Snippet } from 'svelte';
	import PreviewControls from './PreviewControls.svelte';

	let { children }: { children: Snippet } = $props();

	let tools = $state<HTMLDivElement | null>(null);
	let hiddenStart = $state(false);
	let hiddenEnd = $state(false);

	function measureOverflow() {
		if (!tools) return;
		hiddenStart = tools.scrollLeft > 1;
		hiddenEnd = tools.scrollLeft + tools.clientWidth < tools.scrollWidth - 1;
	}

	function scrollSideways(event: WheelEvent) {
		if (!tools || event.deltaX !== 0 || tools.scrollWidth <= tools.clientWidth) return;
		event.preventDefault();
		tools.scrollLeft += event.deltaY;
	}

	$effect(() => {
		if (!tools) return;
		const element = tools;
		const observer = new ResizeObserver(measureOverflow);
		observer.observe(element);
		for (const child of element.children) observer.observe(child);
		element.addEventListener('wheel', scrollSideways, { passive: false });
		measureOverflow();
		return () => {
			observer.disconnect();
			element.removeEventListener('wheel', scrollSideways);
		};
	});
</script>

<div class="flex items-center gap-3 px-4 py-1.5 bg-[var(--color-surface-muted)] border-t border-[var(--color-line)]">
	<div
		bind:this={tools}
		onscroll={measureOverflow}
		class="editor-bar-tools flex min-w-0 flex-1 items-center gap-4 overflow-x-auto no-scrollbar whitespace-nowrap"
		class:fade-start={hiddenStart}
		class:fade-end={hiddenEnd}
	>
		{@render children()}
	</div>
	<div class="w-px h-4 shrink-0 bg-[var(--color-line)]"></div>
	<PreviewControls />
</div>

<style>
	.editor-bar-tools > :global(*) {
		flex-shrink: 0;
	}

	.fade-start {
		mask-image: linear-gradient(to right, transparent, black 2rem);
	}

	.fade-end {
		mask-image: linear-gradient(to left, transparent, black 2rem);
	}

	.fade-start.fade-end {
		mask-image: linear-gradient(to right, transparent, black 2rem, black calc(100% - 2rem), transparent);
	}
</style>
