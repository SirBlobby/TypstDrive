<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import type * as Y from 'yjs';
	import ZoomControl from '../editor/ZoomControl.svelte';
	import MathQuickAdd from '../editor/insert/MathQuickAdd.svelte';
	import { insertDialogStore } from '#lib/ts/editor/insert-dialog';
	import { setRuleArgument } from '#lib/ts/editor/page-settings';
	import { startCommentOnSelection } from '#lib/ts/review/comments';
	import { editorViewStore } from '#lib/ts/store';
	import { fetchAvailableFonts, type FontGroup } from '#lib/ts/integrations/font-library';

	let { projectId, activeText, directEditing, canComment, onFilesChanged, onOpenPageSettings }: {
		projectId: string;
		activeText: Y.Text | null;
		directEditing: boolean;
		canComment: boolean;
		onFilesChanged: () => void;
		onOpenPageSettings: () => void;
	} = $props();

	let fileInput = $state<HTMLInputElement | null>(null);
	let fontGroups = $state<FontGroup[]>([]);
	$effect(() => {
		fetchAvailableFonts({ projectId }).then((groups) => (fontGroups = groups));
	});

	function applyFormat(prefix: string, suffix: string, defaultText: string = '') {
		const view = $editorViewStore;
		if (!view) return;
		const selection = view.state.selection.main;
		const selectedText = view.state.doc.sliceString(selection.from, selection.to);
		const replacement = prefix + (selectedText || defaultText) + suffix;
		view.dispatch({
			changes: { from: selection.from, to: selection.to, insert: replacement },
			selection: { anchor: selection.from + prefix.length, head: selection.from + prefix.length + (selectedText || defaultText).length }
		});
		view.focus();
	}

	function setFont(font: string) {
		if (activeText) setRuleArgument(activeText, 'text', 'font', `"${font}"`);
	}

	function handleUpload(e: Event) {
		const target = e.target as HTMLInputElement;
		if (!target.files || target.files.length === 0) return;
		const file = target.files[0];
		const form = new FormData();
		form.append('file', file);
		fetch(`/api/projects/${projectId}/files/upload`, { method: 'POST', body: form })
			.then((res) => res.json())
			.then(() => {
				const lower = file.name.toLowerCase();
				const view = $editorViewStore;
				if (view) {
					const selection = view.state.selection.main;
					let replacement = '';
					if (lower.endsWith('.ttf') || lower.endsWith('.otf')) {
						replacement = `// Font ${file.name} uploaded — use #set text(font: "Family Name")\n`;
					} else {
						replacement = `#image("${file.name}")\n`;
					}
					view.dispatch({
						changes: { from: selection.from, to: selection.to, insert: replacement },
						selection: { anchor: selection.from + replacement.length }
					});
					view.focus();
				}
				onFilesChanged();
			})
			.catch((err) => {
				console.error(err);
				alert('Failed to upload file');
			});
		target.value = '';
	}
</script>

<div class="flex items-center px-4 py-1.5 bg-[var(--color-surface-muted)] border-t border-[var(--color-line)] gap-4 overflow-x-auto no-scrollbar">
	<div class="flex items-center gap-1">
		<button onclick={() => applyFormat('*', '*', 'bold')} class="p-1.5 text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)] rounded transition-colors" title="Bold"><Icon icon="mdi:format-bold" class="text-lg" /></button>
		<button onclick={() => applyFormat('_', '_', 'italic')} class="p-1.5 text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)] rounded transition-colors" title="Italic"><Icon icon="mdi:format-italic" class="text-lg" /></button>
		<button onclick={() => applyFormat('`', '`', 'code')} class="p-1.5 text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)] rounded transition-colors" title="Code"><Icon icon="mdi:code-tags" class="text-lg" /></button>
		<div class="w-px h-4 mx-1 bg-[var(--color-line)]"></div>
		<button onclick={() => applyFormat('$ ', ' $', 'x = y')} class="p-1.5 text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)] rounded transition-colors" title="Math (Inline)"><Icon icon="mdi:sigma" class="text-lg" /></button>
		<MathQuickAdd language="typst" />
		<button onclick={() => applyFormat('- ', '', 'List item')} class="p-1.5 text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)] rounded transition-colors" title="Bullet List"><Icon icon="mdi:format-list-bulleted" class="text-lg" /></button>
		<button onclick={() => applyFormat('+ ', '', 'Numbered item')} class="p-1.5 text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)] rounded transition-colors" title="Numbered List"><Icon icon="mdi:format-list-numbered" class="text-lg" /></button>
		<div class="w-px h-4 mx-1 bg-[var(--color-line)]"></div>
		{#if canComment}
			<button onclick={startCommentOnSelection} class="p-1.5 text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)] rounded transition-colors" title="Comment on selection"><Icon icon="mdi:comment-plus-outline" class="text-lg" /></button>
		{/if}
		<input type="file" bind:this={fileInput} onchange={handleUpload} class="hidden" accept="image/*,.ttf,.otf" />
		{#if directEditing}
			<button onclick={() => insertDialogStore.set('image')} class="p-1.5 text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)] rounded transition-colors" title="Insert image"><Icon icon="mdi:image-search-outline" class="text-lg" /></button>
			<button onclick={() => insertDialogStore.set('table')} class="p-1.5 text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)] rounded transition-colors" title="Insert table"><Icon icon="mdi:table" class="text-lg" /></button>
			<button onclick={() => fileInput?.click()} class="p-1.5 text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)] rounded transition-colors" title="Upload Image / Font"><Icon icon="mdi:image-plus" class="text-lg" /></button>
		{/if}
	</div>

	<div class="w-px h-4 bg-[var(--color-line)]"></div>

	<div class="flex items-center gap-2">
		<label for="project-font-select" class="text-[11px] font-semibold uppercase tracking-wider opacity-60">Font</label>
		<select id="project-font-select" onchange={(e) => setFont(e.currentTarget.value)} class="bg-[var(--theme-bg)] text-[var(--theme-text)] border border-[var(--theme-border)] text-xs rounded shadow-sm block py-1 pl-2 pr-6 appearance-none cursor-pointer">
			<option value="New Computer Modern">Default (New CM)</option>
			<option value="Libertinus Serif">Libertinus Serif</option>
			<option value="PT Sans">PT Sans</option>
			<option value="Roboto">Roboto</option>
			{#each fontGroups as group (group.label)}
				<optgroup label={group.label}>
					{#each group.families as font (font)}
						<option value={font}>{font}</option>
					{/each}
				</optgroup>
			{/each}
		</select>
	</div>

	<div class="w-px h-4 bg-[var(--color-line)]"></div>

	{#if directEditing}
		<button onclick={onOpenPageSettings} class="flex items-center gap-1.5 px-3 py-1 text-[11px] font-semibold bg-[var(--theme-bg)] text-[var(--theme-text)] border border-[var(--theme-border)] rounded shadow-sm transition-colors opacity-90 hover:opacity-100">
			<Icon icon="mdi:file-document-edit-outline" class="text-sm" /> Page Settings
		</button>
		<div class="w-px h-4 bg-[var(--color-line)]"></div>
	{/if}

	<ZoomControl />

	<div class="flex-grow"></div>
</div>
