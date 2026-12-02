<script lang="ts">
	import { tick, untrack } from 'svelte';
	import * as Y from 'yjs';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import type { OpenFile } from '#lib/ts/collab/yjs-project';
	import { applyReplacements, captureTargets, type ReplaceTarget } from '#lib/ts/collab/replace-in-files';
	import { buildMatcher, MAX_MATCHES, replacementAt, searchFiles, type FindOptions, type TextMatch } from '#lib/ts/editor/find-in-files';

	let {
		files,
		options,
		replacing,
		replaceText = $bindable(''),
		summary = $bindable(''),
		status = $bindable(''),
		onReveal
	}: {
		files: OpenFile[];
		/** The search, with its query already debounced by the dialog. */
		options: FindOptions;
		replacing: boolean;
		replaceText?: string;
		/** "N matches in M files", for the dialog to show. */
		summary?: string;
		/** The outcome of the last replacement. */
		status?: string;
		onReveal: (fileId: string, offset: number, options: FindOptions) => void;
	} = $props();

	type Row = { key: string; entry: OpenFile; fileIndex: number; source: string; match: TextMatch; target: ReplaceTarget | null };

	let selectedIndex = $state(0);
	let version = $state(0);
	let skippedKeys = $state<{ fileId: string; position: Y.RelativePosition }[]>([]);
	let rowElements = $state<HTMLElement[]>([]);
	let listElement: HTMLElement | undefined = $state();
	let replaceInput: HTMLInputElement | undefined = $state();
	let anchor: { fileId: string; position: Y.RelativePosition } | null = null;

	let matcher = $derived(buildMatcher(options));

	let results = $derived.by(() => {
		void version;
		if (!matcher?.ok) return { rows: [] as Row[], truncated: false, fileCount: 0 };
		const byId = new Map(files.map((entry) => [entry.fileId, entry]));
		const found = searchFiles(files.map((entry) => ({ id: entry.fileId, path: entry.path, text: entry.text.toString() })), matcher.regex);
		const order = [...new Set(found.results.map((result) => result.fileId))];
		// Pinning matches costs a walk of the document per match, so only Replace mode does it.
		const targets = new Map<string, ReplaceTarget[]>();
		if (replacing) {
			for (const fileId of order) {
				targets.set(fileId, captureTargets(byId.get(fileId)!.text, found.results.filter((result) => result.fileId === fileId).map((result) => result.match)));
			}
		}
		const seen = new Map<string, number>();
		const rows = found.results.map((result): Row => {
			const index = seen.get(result.fileId) ?? 0;
			seen.set(result.fileId, index + 1);
			return {
				key: `${result.fileId}:${result.match.from}`,
				entry: byId.get(result.fileId)!,
				fileIndex: order.indexOf(result.fileId),
				source: result.text,
				match: result.match,
				target: targets.get(result.fileId)?.[index] ?? null
			};
		});
		return { rows, truncated: found.truncated, fileCount: found.fileCount };
	});
	let rows = $derived(results.rows);

	let skipped = $derived.by(() => {
		void version;
		const keys = new Set<string>();
		for (const { fileId, position: relative } of skippedKeys) {
			const entry = files.find((file) => file.fileId === fileId);
			const absolute = entry && Y.createAbsolutePositionFromRelativePosition(relative, entry.doc);
			if (absolute) keys.add(`${fileId}:${absolute.index}`);
		}
		return keys;
	});
	let ticked = $derived(rows.filter((row) => !skipped.has(row.key)));
	let selected = $derived(rows[selectedIndex] as Row | undefined);

	let preview = $derived.by(() => {
		if (!selected) return null;
		const lines = selected.source.split('\n');
		const first = Math.max(1, selected.match.line - 2);
		const last = Math.min(lines.length, first + 5);
		return { first, lines: lines.slice(first - 1, last).map((line) => line.replace(/\r$/, '')) };
	});

	$effect(() => {
		const count = results.truncated ? `${MAX_MATCHES}+` : String(rows.length);
		summary = matcher?.ok ? `${count} ${rows.length === 1 ? 'match' : 'matches'} in ${results.fileCount} ${results.fileCount === 1 ? 'file' : 'files'}` : '';
	});

	$effect(() => {
		void options;
		selectedIndex = 0;
		anchor = null;
		skippedKeys = [];
		status = '';
	});

	// Keep the selection on the same match when results refresh after edits.
	$effect(() => {
		const current = rows;
		untrack(() => {
			const entry = anchor && files.find((file) => file.fileId === anchor!.fileId);
			const at = entry && anchor ? Y.createAbsolutePositionFromRelativePosition(anchor.position, entry.doc)?.index : undefined;
			const kept = at === undefined ? -1 : current.findIndex((row) => row.entry === entry && row.match.from === at);
			if (kept !== -1) selectedIndex = kept;
			else if (selectedIndex >= current.length) selectedIndex = Math.max(0, current.length - 1);
		});
	});

	$effect(() => {
		// Throttled rather than debounced, so steady typing by a collaborator still refreshes.
		let timer: ReturnType<typeof setTimeout> | undefined;
		const schedule = () => {
			timer ??= setTimeout(() => {
				timer = undefined;
				version++;
			}, 150);
		};
		for (const entry of files) entry.text.observe(schedule);
		return () => {
			clearTimeout(timer);
			for (const entry of files) entry.text.unobserve(schedule);
		};
	});

	export function focusReplace() {
		replaceInput?.focus();
	}

	/** Handles a key for the Text tab; returns whether it was used. */
	export function handleKey(event: KeyboardEvent): boolean {
		const target = event.target as HTMLElement;
		if (event.key === 'ArrowDown') { select(Math.min(selectedIndex + 1, Math.max(0, rows.length - 1))); return true; }
		if (event.key === 'ArrowUp') { select(Math.max(selectedIndex - 1, 0)); return true; }
		if (event.key === 'Enter' && target.tagName !== 'BUTTON') {
			if (replacing && target === replaceInput) replaceSelected();
			else reveal(selected);
			return true;
		}
		if (event.key === ' ' && replacing && target.closest('[data-field="results"]') && selected) {
			toggle(selected);
			return true;
		}
		return false;
	}

	function select(index: number) {
		selectedIndex = index;
		const row = rows[index];
		anchor = row ? { fileId: row.entry.fileId, position: Y.createRelativePositionFromTypeIndex(row.entry.text, row.match.from) } : null;
		tick().then(() => rowElements[index]?.scrollIntoView({ block: 'nearest' }));
	}

	function replacement(row: Row) {
		if (!matcher?.ok) return replaceText;
		return replacementAt(row.source, matcher.regex, row.match.from, replaceText, options.regex)?.replacement ?? replaceText;
	}

	function toggle(row: Row) {
		if (skipped.has(row.key)) {
			skippedKeys = skippedKeys.filter(({ fileId, position: relative }) => {
				if (fileId !== row.entry.fileId) return true;
				return Y.createAbsolutePositionFromRelativePosition(relative, row.entry.doc)?.index !== row.match.from;
			});
		} else {
			skippedKeys = [...skippedKeys, { fileId: row.entry.fileId, position: Y.createRelativePositionFromTypeIndex(row.entry.text, row.match.from) }];
		}
	}

	function reveal(row: Row | undefined) {
		if (row) onReveal(row.entry.fileId, row.match.from, options);
	}

	function replaceRows(chosen: Row[]) {
		if (!replacing || !matcher?.ok || !chosen.length) return null;
		const pattern = matcher.regex;
		let replaced = 0;
		let skippedCount = 0;
		const byFile = new Map<OpenFile, Row[]>();
		for (const row of chosen) byFile.set(row.entry, [...(byFile.get(row.entry) ?? []), row]);
		for (const [entry, fileRows] of byFile) {
			if (!entry.provider.synced) {
				skippedCount += fileRows.length;
				continue;
			}
			const targets = fileRows.flatMap((row) => (row.target ? [row.target] : []));
			const result = applyReplacements(entry.text, targets, (current, from) => replacementAt(current, pattern, from, replaceText, options.regex));
			skippedCount += fileRows.length - targets.length + result.skipped;
			replaced += result.replaced;
		}
		version++;
		status = `Replaced ${replaced} ${replaced === 1 ? 'match' : 'matches'}${skippedCount ? `, skipped ${skippedCount} that changed` : ''}.`;
		return replaced;
	}

	function replaceSelected() {
		const row = selected;
		if (!row) return;
		const end = row.match.from + replacement(row).length;
		if (!replaceRows([row])) return;
		const next = rows.findIndex((candidate) => candidate.fileIndex > row.fileIndex || (candidate.fileIndex === row.fileIndex && candidate.match.from >= end));
		select(next === -1 ? Math.max(0, rows.length - 1) : next);
	}

	function replaceAll() {
		replaceRows(ticked);
		select(0);
	}

	function fileName(path: string) {
		return path.split('/').pop() ?? path;
	}

	function segments(match: TextMatch) {
		const start = Math.max(0, match.column - 40);
		const before = match.lineText.slice(start, match.column);
		return {
			before: (start > 0 ? '…' : '') + (start > 0 ? before : before.trimStart()),
			after: match.lineText.slice(match.column + match.text.length)
		};
	}
</script>

{#if replacing}
	<div class="flex shrink-0 items-center gap-2 border-b border-[var(--color-line)] px-3">
		<Icon icon="mdi:find-replace" class="shrink-0 text-lg text-[var(--color-ink-muted)]" />
		<input
			bind:this={replaceInput}
			bind:value={replaceText}
			type="text"
			spellcheck="false"
			aria-label="Replace with"
			placeholder={options.regex ? 'Replace with ($1, $& for groups)…' : 'Replace with…'}
			class="min-w-0 flex-1 bg-transparent py-2.5 text-sm placeholder:text-[var(--color-ink-muted)] focus:outline-none"
		/>
		<button onclick={replaceSelected} disabled={!selected} class="rounded border border-[var(--color-line)] px-2 py-1 text-xs hover:bg-[var(--color-surface-sunken)] disabled:opacity-50">Replace</button>
		<button onclick={replaceAll} disabled={!ticked.length} class="rounded bg-[var(--color-accent)] px-2 py-1 text-xs font-medium text-[var(--color-surface)] hover:opacity-90 disabled:opacity-50">Replace all ({ticked.length})</button>
	</div>
{/if}
{#if matcher && !matcher.ok}
	<p class="shrink-0 border-b border-[var(--color-line)] px-3 py-1 text-xs text-[var(--color-danger)]" role="alert">{matcher.error}</p>
{/if}

<div
	class="h-64 min-h-0 shrink overflow-y-auto py-1 focus:outline-none"
	role="listbox"
	aria-label="Matches"
	aria-activedescendant={selected ? `text-match-${selectedIndex}` : undefined}
	tabindex="0"
	data-field="results"
	bind:this={listElement}
>
	{#if !matcher}
		<p class="px-3 py-4 text-center text-sm text-[var(--color-ink-muted)]">{options.regex ? 'Type a pattern to search the text of every file.' : 'Type at least 2 characters to search the text of every file.'}</p>
	{:else if matcher.ok && rows.length === 0}
		<p class="px-3 py-4 text-center text-sm text-[var(--color-ink-muted)]">No matches.</p>
	{/if}
	{#each rows as row, index (row.key)}
		{@const parts = segments(row.match)}
		{@const active = index === selectedIndex}
		<!-- The listbox keeps focus and handles the keyboard; options are tracked with aria-activedescendant. -->
		<!-- svelte-ignore a11y_click_events_have_key_events, a11y_interactive_supports_focus -->
		<div
			bind:this={rowElements[index]}
			id="text-match-{index}"
			role="option"
			aria-selected={active}
			title={`${row.entry.path}:${row.match.line}`}
			onclick={() => { select(index); listElement?.focus(); }}
			ondblclick={() => reveal(row)}
			class="flex cursor-default items-center gap-2 px-3 py-1 font-mono text-xs {active ? 'bg-[var(--color-accent-soft)]' : 'hover:bg-[var(--color-surface-muted)]'}"
		>
			{#if replacing}
				<input type="checkbox" tabindex="-1" checked={!skipped.has(row.key)} onclick={(event) => { event.stopPropagation(); toggle(row); }} aria-label="Include this match" class="shrink-0 accent-[var(--color-accent)]" />
			{/if}
			<span class="min-w-0 flex-1 truncate whitespace-pre">{parts.before}{#if replacing}<del class="rounded-sm bg-[color-mix(in_srgb,var(--color-danger)_18%,transparent)] text-[var(--color-danger)]">{row.match.text}</del><ins class="rounded-sm bg-[color-mix(in_srgb,var(--color-success)_18%,transparent)] text-[var(--color-success)] no-underline">{replacement(row)}</ins>{:else}<mark class="rounded-sm bg-[color-mix(in_srgb,var(--color-accent)_28%,transparent)] text-inherit">{row.match.text}</mark>{/if}{parts.after}</span>
			<span class="shrink-0 font-sans text-[11px] text-[var(--color-ink-muted)]">{fileName(row.entry.path)} <span class="tabular-nums">{row.match.line}</span></span>
		</div>
	{/each}
	{#if results.truncated}
		<p class="px-3 py-2 text-center text-xs text-[var(--color-ink-muted)]">Showing the first {MAX_MATCHES} matches. Refine the search to see more.</p>
	{/if}
</div>

<div class="h-40 shrink-0 overflow-hidden border-t border-[var(--color-line)] bg-[var(--color-surface-muted)]">
	{#if selected && preview}
		<div class="truncate px-3 pt-1.5 text-[11px] text-[var(--color-ink-muted)]">{selected.entry.path}</div>
		<pre class="overflow-hidden px-3 py-1 font-mono text-xs leading-5" aria-label="Preview">{#each preview.lines as line, i}{@const number = preview.first + i}<span class="inline-block w-8 select-none pr-3 text-right tabular-nums text-[var(--color-ink-muted)]">{number}</span>{#if number === selected.match.line}{line.slice(0, selected.match.column)}{#if replacing}<del class="bg-[color-mix(in_srgb,var(--color-danger)_18%,transparent)] text-[var(--color-danger)]">{selected.match.text}</del><ins class="bg-[color-mix(in_srgb,var(--color-success)_18%,transparent)] text-[var(--color-success)] no-underline">{replacement(selected)}</ins>{:else}<mark class="bg-[color-mix(in_srgb,var(--color-accent)_28%,transparent)] text-inherit">{selected.match.text}</mark>{/if}{line.slice(selected.match.column + selected.match.text.length)}{:else}{line}{/if}{'\n'}{/each}</pre>
	{:else}
		<p class="px-3 py-4 text-center text-xs text-[var(--color-ink-muted)]">Select a match to preview it.</p>
	{/if}
</div>
