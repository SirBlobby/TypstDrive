<script lang="ts">
	import type { PageMark } from '#lib/ts/preview/live/page-marks.svelte';

	let { marks, page }: { marks: PageMark[]; page: number } = $props();
</script>

{#each marks as mark (mark.id)}
	{#each mark.boxes as box}
		{#if box.page === page}
			<span
				class={mark.kind === 'comment' ? 'comment-box' : 'cursor-box'}
				class:active={mark.kind === 'comment' && mark.active}
				style="left: {box.x * 100}%; top: {box.y * 100}%; width: {box.width * 100}%; height: {box.height * 100}%; {mark.kind === 'cursor' ? `background-color: ${mark.color};` : ''}"
			></span>
		{/if}
	{/each}
	{#if mark.kind === 'cursor' && mark.caret?.page === page}
		<span
			class="remote-caret"
			style="left: {mark.caret.x * 100}%; top: {mark.caret.y * 100}%; height: {mark.caret.height * 100}%; background-color: {mark.color};"
		>
			<span class="remote-name" style="background-color: {mark.color};">{mark.name}</span>
		</span>
	{/if}
{/each}

<style>
	.comment-box,
	.cursor-box,
	.remote-caret {
		position: absolute;
		pointer-events: none;
	}

	.comment-box {
		background: rgba(250, 204, 21, 0.22);
		border-bottom: 2px solid rgba(234, 179, 8, 0.85);
	}

	.comment-box.active {
		background: rgba(250, 204, 21, 0.45);
	}

	.cursor-box {
		opacity: 0.25;
	}

	.remote-caret {
		width: 2px;
		margin-left: -1px;
	}

	.remote-name {
		position: absolute;
		bottom: 100%;
		left: 0;
		padding: 0 4px;
		border-radius: 3px 3px 3px 0;
		color: white;
		font-size: 10px;
		font-weight: 600;
		line-height: 14px;
		white-space: nowrap;
	}
</style>
