<script lang="ts">
	import { onDestroy } from 'svelte';
	import { activeThreadStore, commentsStore } from '#lib/ts/review/comments';
	import type { MarkSource, PageMarks } from '#lib/ts/preview/live/page-marks.svelte';

	let { marks, sources }: { marks: PageMarks; sources: () => MarkSource[] } = $props();

	const REFRESH_DELAY_MS = 150;
	let revision = $state(0);

	$effect(() => {
		let timer: ReturnType<typeof setTimeout> | undefined;
		const refresh = () => {
			timer ??= setTimeout(() => {
				timer = undefined;
				revision++;
			}, REFRESH_DELAY_MS);
		};
		const watched = sources();
		for (const source of watched) {
			source.doc.on('update', refresh);
			source.awareness?.on('change', refresh);
		}
		return () => {
			clearTimeout(timer);
			for (const source of watched) {
				source.doc.off('update', refresh);
				source.awareness?.off('change', refresh);
			}
		};
	});

	$effect(() => {
		void revision;
		marks.update(sources(), $commentsStore, $activeThreadStore);
	});

	onDestroy(() => marks.clear());
</script>
