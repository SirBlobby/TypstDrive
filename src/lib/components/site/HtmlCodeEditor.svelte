<script lang="ts">
	import { onMount } from 'svelte';
	import { EditorState } from '@codemirror/state';
	import { Decoration, EditorView, keymap, lineNumbers, MatchDecorator, ViewPlugin, type DecorationSet, type ViewUpdate } from '@codemirror/view';
	import { defaultKeymap, history, historyKeymap, indentWithTab } from '@codemirror/commands';
	import { html } from '@codemirror/lang-html';
	import { getThemeExtension } from '#lib/ts/themes/editor-theme';
	import { darkModeStore, themeStore } from '#lib/ts/store';

	let { value = $bindable(''), label }: { value?: string; label: string } = $props();

	let host: HTMLDivElement;
	let view: EditorView | null = null;

	const templateTags = new MatchDecorator({
		regexp: /\{\{[^{}]*\}\}/g,
		decoration: Decoration.mark({ class: 'cm-template-tag' })
	});

	const templateHighlighting = ViewPlugin.fromClass(
		class {
			decorations: DecorationSet;
			constructor(editor: EditorView) {
				this.decorations = templateTags.createDeco(editor);
			}
			update(update: ViewUpdate) {
				this.decorations = templateTags.updateDeco(update, this.decorations);
			}
		},
		{ decorations: (plugin) => plugin.decorations }
	);

	const layout = EditorView.theme({
		'&': { height: '100%', fontSize: '12px' },
		'.cm-scroller': { fontFamily: 'ui-monospace, SFMono-Regular, Menlo, Consolas, monospace', lineHeight: '1.6' },
		'.cm-template-tag': { color: 'var(--color-accent)', backgroundColor: 'color-mix(in srgb, var(--color-accent) 14%, transparent)', borderRadius: '3px', fontWeight: '600' }
	});

	function extensions() {
		return [
			lineNumbers(),
			history(),
			keymap.of([indentWithTab, ...defaultKeymap, ...historyKeymap]),
			html(),
			templateHighlighting,
			layout,
			EditorView.lineWrapping,
			EditorView.contentAttributes.of({ 'aria-label': label, spellcheck: 'false' }),
			getThemeExtension($themeStore, $darkModeStore),
			EditorView.updateListener.of((update) => {
				if (update.docChanged) value = update.state.doc.toString();
			})
		];
	}

	$effect(() => {
		const text = value;
		if (view && text !== view.state.doc.toString()) {
			view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: text } });
		}
	});

	$effect(() => {
		void $themeStore;
		void $darkModeStore;
		view?.setState(EditorState.create({ doc: view.state.doc, extensions: extensions() }));
	});

	onMount(() => {
		view = new EditorView({ parent: host, state: EditorState.create({ doc: value, extensions: extensions() }) });
		return () => view?.destroy();
	});
</script>

<div bind:this={host} class="h-[30rem] overflow-hidden rounded-md border border-[var(--color-line)] focus-within:border-[var(--color-accent)]"></div>
