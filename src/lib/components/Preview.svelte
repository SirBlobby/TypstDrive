<script lang="ts">
	import type { Diagnostic } from '#lib/ts/preview/typst-api';
	import { documentZoomStore } from '../ts/store';
	import { safeSvg } from '#lib/ts/preview/safe-svg';
	import { onDestroy, untrack } from 'svelte';
	import { previewPagesStore, previewRequestStore, setZoom } from '#lib/ts/preview/preview-controls';
	import { currentPage, fittingZoom, scrollToPage } from '#lib/ts/preview/preview-navigation';
	import type { Caret, PagePoint, SelectionBox } from '#lib/ts/preview/typst-api';
	import PageMarkOverlay from './preview/PageMarkOverlay.svelte';
	import type { PageMark } from '#lib/ts/preview/live/page-marks.svelte';
	import type { PageGesture } from '#lib/ts/preview/live/preview-typing.svelte';

	let {
		svgs = [],
		jumpTo = null,
		caret = null,
		selection = [],
		marks = [],
		caretWarning = false,
		onPageClick,
		onPageDrag,
		onCommentClick,
		onVisiblePages
	}: {
		svgs?: string[];
		jumpTo?: (PagePoint & { seq: number }) | null;
		caret?: Caret | null;
		selection?: SelectionBox[];
		marks?: PageMark[];
		caretWarning?: boolean;
		onPageClick?: (point: PagePoint, gesture: PageGesture) => void;
		onPageDrag?: (start: PagePoint, end: PagePoint) => void;
		onCommentClick?: (threadId: string) => void;
		onVisiblePages?: (pages: number[]) => void;
	} = $props();

	const PX_PER_UNIT: Record<string, number> = { pt: 96 / 72, px: 1, '': 1 };
	function pageSize(svg: string): { width: number; height: number } | null {
		const root = svg.slice(0, svg.indexOf('>') + 1);
		const w = /\swidth="([\d.]+)(pt|px)?"/.exec(root);
		const h = /\sheight="([\d.]+)(pt|px)?"/.exec(root);
		if (!w || !h) return null;
		const width = parseFloat(w[1]) * PX_PER_UNIT[w[2] ?? ''];
		const height = parseFloat(h[1]) * PX_PER_UNIT[h[2] ?? ''];
		return width > 0 && height > 0 ? { width, height } : null;
	}

	type PreparedPage = { id: number; svg: string; size: { width: number; height: number } | null };
	type ShownPage = PreparedPage & { key: string };
	let preparedPages = new Map<string, PreparedPage>();
	let nextPageId = 0;

	function preparePages(rawPages: string[]): ShownPage[] {
		const nextPrepared = new Map<string, PreparedPage>();
		const occurrences = new Map<number, number>();
		const result = rawPages.map((raw) => {
			let prepared = nextPrepared.get(raw) ?? preparedPages.get(raw);
			if (!prepared) {
				const svg = safeSvg(raw);
				prepared = { id: nextPageId++, svg, size: pageSize(svg) };
			}
			nextPrepared.set(raw, prepared);
			const occurrence = occurrences.get(prepared.id) ?? 0;
			occurrences.set(prepared.id, occurrence + 1);
			return { ...prepared, key: `${prepared.id}:${occurrence}` };
		});
		preparedPages = nextPrepared;
		return result;
	}

	let pages = $derived(preparePages(svgs));
	let maxPageWidth = $derived(Math.max(0, ...pages.map((page) => page.size?.width ?? 0)));
	let columnWidth = $derived(maxPageWidth > 0 ? `width: min(${maxPageWidth}px, 100%);` : '');

	const MARKER_MS = 900;
	let viewport: HTMLDivElement;
	let marker = $state<(PagePoint & { seq: number }) | null>(null);
	let markerTimer: ReturnType<typeof setTimeout> | undefined;

	$effect(() => {
		if (jumpTo) untrack(() => scrollToPoint(jumpTo!));
	});

	function scrollToPoint(target: PagePoint & { seq: number }) {
		const page = viewport?.querySelector<HTMLElement>(`[data-page="${target.page}"]`);
		if (!page) return;
		const pageRect = page.getBoundingClientRect();
		const viewRect = viewport.getBoundingClientRect();
		viewport.scrollTo({
			top: viewport.scrollTop + pageRect.top - viewRect.top + target.y * pageRect.height - viewport.clientHeight / 2,
			left: viewport.scrollLeft + pageRect.left - viewRect.left + target.x * pageRect.width - viewport.clientWidth / 2,
			behavior: 'smooth'
		});
		marker = target;
		clearTimeout(markerTimer);
		markerTimer = setTimeout(() => (marker = null), MARKER_MS);
	}

	$effect(() => {
		const count = pages.length;
		if (!onVisiblePages || !viewport || count === 0) return;
		const report = onVisiblePages;
		const visible = new Set<number>();
		const observer = new IntersectionObserver(
			(entries) => {
				for (const entry of entries) {
					const page = Number((entry.target as HTMLElement).dataset.page);
					if (entry.isIntersecting) visible.add(page);
					else visible.delete(page);
				}
				report([...visible].sort((first, second) => first - second));
			},
			{ root: viewport, rootMargin: '50% 0px' }
		);
		for (const element of viewport.querySelectorAll<HTMLElement>('[data-page]')) observer.observe(element);
		return () => observer.disconnect();
	});

	let handledRequest = $previewRequestStore?.sequence ?? 0;
	let pageCheckQueued = false;

	function reportPages() {
		pageCheckQueued = false;
		if (!viewport) return;
		previewPagesStore.set({ current: pages.length > 0 ? currentPage(viewport) : 0, total: pages.length });
	}

	function queuePageReport() {
		if (pageCheckQueued) return;
		pageCheckQueued = true;
		requestAnimationFrame(reportPages);
	}

	$effect(() => {
		void pages.length;
		void $documentZoomStore;
		queuePageReport();
	});

	$effect(() => {
		const request = $previewRequestStore;
		if (!request || request.sequence <= handledRequest || !viewport) return;
		handledRequest = request.sequence;
		untrack(() => {
			if (request.kind === 'page') {
				scrollToPage(viewport, request.page);
				return;
			}
			const visiblePage = currentPage(viewport);
			const zoom = fittingZoom(viewport, request.kind);
			if (zoom === null) return;
			setZoom(zoom);
			if (request.kind === 'fit-page' && visiblePage > 0) setTimeout(() => scrollToPage(viewport, visiblePage), 250);
		});
	});

	onDestroy(() => previewPagesStore.set({ current: 0, total: 0 }));

	const DRAG_DISTANCE = 4;
	let dragStart: { point: PagePoint; clientX: number; clientY: number } | null = null;
	let dragged = false;
	let caretElement = $state<HTMLElement | null>(null);
	let caretPosition = $derived(caret ? `${caret.page}:${caret.x}:${caret.y}` : '');

	$effect(() => {
		if (caretPosition) caretElement?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
	});

	function pointOnPage(event: MouseEvent, element: Element): PagePoint {
		const rect = element.getBoundingClientRect();
		return {
			page: Number((element as HTMLElement).dataset.page),
			x: (event.clientX - rect.left) / rect.width,
			y: (event.clientY - rect.top) / rect.height
		};
	}

	function startDrag(event: MouseEvent) {
		dragged = false;
		if (!onPageDrag || event.button !== 0 || (event.target as Element).closest('a')) return;
		event.preventDefault();
		dragStart = { point: pointOnPage(event, event.currentTarget as Element), clientX: event.clientX, clientY: event.clientY };
	}

	function drag(event: MouseEvent) {
		if (!dragStart || !onPageDrag) return;
		if (!dragged && Math.hypot(event.clientX - dragStart.clientX, event.clientY - dragStart.clientY) < DRAG_DISTANCE) return;
		const pageElement = document.elementFromPoint(event.clientX, event.clientY)?.closest('[data-page]');
		if (!pageElement || !viewport.contains(pageElement)) return;
		dragged = true;
		onPageDrag(dragStart.point, pointOnPage(event, pageElement));
	}

	function commentAt(point: PagePoint): string | null {
		for (const mark of marks) {
			if (mark.kind !== 'comment') continue;
			const isInside = mark.boxes.some(
				(box) => box.page === point.page && point.x >= box.x && point.x <= box.x + box.width && point.y >= box.y && point.y <= box.y + box.height
			);
			if (isInside) return mark.threadId;
		}
		return null;
	}

	function pageClick(event: MouseEvent) {
		if (dragged) return;
		if (!onPageClick || !window.getSelection()?.isCollapsed) return;
		if ((event.target as Element).closest('a')) return;
		const point = pointOnPage(event, event.currentTarget as Element);
		const threadId = event.detail === 1 && !event.shiftKey ? commentAt(point) : null;
		if (threadId) onCommentClick?.(threadId);
		onPageClick(point, { extend: event.shiftKey, clicks: event.detail });
	}
</script>

<svelte:window onmousemove={drag} onmouseup={() => (dragStart = null)} />

<div bind:this={viewport} onscroll={queuePageReport} class="relative h-full min-h-0 w-full overflow-auto bg-transparent py-8 px-4 flex flex-col items-center gap-8">
	<div class="flex flex-col items-center gap-8 transition-transform duration-200" style="transform: scale({$documentZoomStore / 100}); transform-origin: top center; {columnWidth}">
		{#if pages.length > 0}
			{#each pages as page, i (page.key)}
				<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
				<div
					data-page={i + 1}
					onmousedown={startDrag}
					onclick={pageClick}
					class="preview-container relative shadow-xl bg-white max-w-full lg:max-w-[95%] w-auto inline-block flex-shrink-0 transition-transform duration-200"
					class:sized={page.size !== null}
					class:cursor-text={onPageDrag !== undefined}
					style={page.size ? `width: ${page.size.width}px; aspect-ratio: ${page.size.width} / ${page.size.height};` : ''}
				>
					{@html page.svg}
					<PageMarkOverlay {marks} page={i + 1} />
					{#each selection as box}
						{#if box.page === i + 1}
							<span
								class="typing-selection"
								style="left: {box.x * 100}%; top: {box.y * 100}%; width: {box.width * 100}%; height: {box.height * 100}%;"
							></span>
						{/if}
					{/each}
					{#if caret?.page === i + 1}
						<span
							bind:this={caretElement}
							class="typing-caret"
							class:warning={caretWarning}
							style="left: {caret.x * 100}%; top: {caret.y * 100}%; height: {caret.height * 100}%;"
						></span>
					{/if}
					{#if marker?.page === i + 1}
						{#key marker.seq}
							<span class="jump-marker" style="left: {marker.x * 100}%; top: {marker.y * 100}%;"></span>
						{/key}
					{/if}
				</div>
			{/each}
		{:else}
			<div class="text-[var(--color-ink-muted)] flex flex-col items-center justify-center h-full">
				<p>Document is empty or compiling...</p>
			</div>
		{/if}
	</div>
</div>

<style>
	.preview-container.sized {
		content-visibility: auto;
	}

	.typing-selection {
		position: absolute;
		background: color-mix(in srgb, var(--color-accent) 30%, transparent);
		pointer-events: none;
	}

	.typing-caret {
		scroll-margin: 4rem;
		position: absolute;
		width: 2px;
		margin-left: -1px;
		background: var(--color-accent);
		pointer-events: none;
		animation: typing-caret 1s step-end infinite;
	}

	.typing-caret.warning {
		background: var(--color-danger);
		box-shadow: 0 0 0 3px color-mix(in srgb, var(--color-danger) 30%, transparent);
		animation: none;
	}

	@keyframes typing-caret {
		50% { opacity: 0; }
	}

	.jump-marker {
		position: absolute;
		width: 1.5rem;
		height: 1.5rem;
		margin: -0.75rem 0 0 -0.75rem;
		border-radius: 9999px;
		background: var(--color-accent);
		pointer-events: none;
		animation: jump-marker 900ms ease-out forwards;
	}

	@keyframes jump-marker {
		from { opacity: 0.6; transform: scale(0.5); }
		to { opacity: 0; transform: scale(2); }
	}

	:global(.preview-container svg) {
		max-width: 100%;
		height: auto;
		display: block;
	}
</style>
