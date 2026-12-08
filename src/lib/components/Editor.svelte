<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { EditorState, Compartment, type Extension } from '@codemirror/state';
	import { EditorView, keymap } from '@codemirror/view';
	import { tooltipsInWorkArea } from '#lib/ts/editor/tooltip-space';
	import { defaultKeymap, indentWithTab } from '@codemirror/commands';
	import { autocompletion, snippetCompletion, type CompletionContext } from '@codemirror/autocomplete';
	import { loadSnippets, snippetCompletions } from '#lib/ts/editor/snippets';
	import { typst_lezer, typstTags } from 'codemirror-lang-typst/lezer';
	import { yCollab, yUndoManagerKeymap } from 'y-codemirror.next';
	import { text, provider } from '#lib/ts/collab/yjs-setup';
	import { getThemeExtension, type ExtraTagStyles } from '#lib/ts/themes/editor-theme';
	import { customThemesStore } from '#lib/ts/themes/custom';
	import { themeStore, darkModeStore, editorViewStore, editorErrors } from '../ts/store';
	import { page } from '$app/state';
	import { LSPPlugin, serverCompletionSource } from '@codemirror/lsp-client';
	import type { LspSession } from '#lib/ts/editor/lsp/session.svelte';
	import { setDiagnostics, lintGutter } from '@codemirror/lint';
	import { typstBracketSettings } from '#lib/ts/editor/brackets';
	import { editorKeybindExtension } from '#lib/ts/editor/keybind-extension';
	import { formatScopeFacet } from '#lib/ts/editor/format';
	import { searchKeymap } from '@codemirror/search';
	import { searchExtensions } from '#lib/ts/editor/search';
	import { editorSettingsStore } from '#lib/ts/editor/settings';
	import { editorPreferenceExtensions } from '#lib/ts/editor/preferences';
	import { loadEditorFont } from '#lib/ts/editor/fonts';
	import { latexEditorExtensions } from '#lib/ts/editor/latex';
	import type { DocumentLanguage } from '#lib/ts/editor/document-language';
	import { editorFileKind, commentMarkerFor, dataFileLanguage } from '#lib/ts/editor/file-kind';
	import { isSlashPaletteOpen, slashCommands } from '#lib/ts/editor/slash/slash-extension';
	import { isSourceHidden } from '#lib/ts/preview/live/hidden-source';
	import { latexPackageLoader } from '#lib/ts/editor/latex-packages';

	const typstTagStyles: ExtraTagStyles = (colors) => [
		{ tag: [typstTags.interpolated, typstTags.listMarker], color: colors.keyword },
		{ tag: typstTags.mathDelimiter, color: colors.string }
	];
	const editorTheme = (themeName: string, isDark: boolean) => getThemeExtension(themeName, isDark, typstTagStyles);

	let {
		ytext = undefined,
		awarenessProvider = undefined,
		undoManager = undefined,
		lsp = null,
		lspPath = undefined,
		filePath = undefined,
		language = 'typst',
		extensions = [],
		slash = null
	}: {
		ytext?: any;
		awarenessProvider?: any;
		undoManager?: any;
		lsp?: LspSession | null;
		lspPath?: string;
		filePath?: string;
		language?: DocumentLanguage;
		extensions?: Extension[];
		slash?: { insertDialogs: boolean; embedDocuments: boolean; canComment: boolean } | null;
	} = $props();

	let editorContainer: HTMLElement;
	let view: EditorView;
	let themeCompartment = new Compartment();
	let lspCompartment = new Compartment();
	let preferencesCompartment = new Compartment();
	let slashCompartment = new Compartment();
	let unsubscribeTheme: () => void;
	let unsubscribeDark: () => void;
	let unsubscribeCustomThemes: () => void;
	let unsubscribeErrors: () => void;
	let unsubscribePreferences: () => void;

	let currentTheme = 'Cerberus';
	let isDark = true;
	let state: EditorState;

	const typstOptions = [
		snippetCompletion("let ${name} = ${value}", { label: "let", type: "keyword", info: "Variable declaration" }),
		snippetCompletion("set ${rule}(${value})", { label: "set", type: "keyword", info: "Set rule" }),
		snippetCompletion("show ${selector}: ${rule}", { label: "show", type: "keyword", info: "Show rule" }),
		snippetCompletion("import \"${module}\": ${items}", { label: "import", type: "keyword", info: "Import module" }),
		snippetCompletion("include \"${file}\"", { label: "include", type: "keyword", info: "Include file" }),
		snippetCompletion("if ${condition} {\n\t${}\n}", { label: "if", type: "keyword", info: "If statement" }),
		snippetCompletion("else {\n\t${}\n}", { label: "else", type: "keyword", info: "Else statement" }),
		snippetCompletion("for ${item} in ${collection} {\n\t${}\n}", { label: "for", type: "keyword", info: "For loop" }),
		snippetCompletion("while ${condition} {\n\t${}\n}", { label: "while", type: "keyword", info: "While loop" }),
		snippetCompletion("break", { label: "break", type: "keyword", info: "Break loop" }),
		snippetCompletion("continue", { label: "continue", type: "keyword", info: "Continue loop" }),
		snippetCompletion("return ${value}", { label: "return", type: "keyword", info: "Return value" }),
		snippetCompletion("context", { label: "context", type: "keyword", info: "Context expression" }),
		snippetCompletion("align(${alignment})[${content}]", { label: "align", type: "function", info: "Align content" }),
		snippetCompletion("page(${content})", { label: "page", type: "function", info: "Page configuration" }),
		snippetCompletion("pagebreak()", { label: "pagebreak", type: "function", info: "Break page" }),
		snippetCompletion("colbreak()", { label: "colbreak", type: "function", info: "Break column" }),
		snippetCompletion("place(${alignment})[${content}]", { label: "place", type: "function", info: "Place content" }),
		snippetCompletion("columns(${2})[${content}]", { label: "columns", type: "function", info: "Multiple columns" }),
		snippetCompletion("pad(${10pt})[${content}]", { label: "pad", type: "function", info: "Pad content" }),
		snippetCompletion("stack(dir: ${ttb}, spacing: ${10pt}, ${items})", { label: "stack", type: "function", info: "Stack items" }),
		snippetCompletion("grid(columns: ${2}, gutter: ${10pt}, ${items})", { label: "grid", type: "function", info: "Grid layout" }),
		snippetCompletion("table(columns: ${2}, ${items})", { label: "table", type: "function", info: "Table layout" }),
		snippetCompletion("rect(width: ${100%}, height: ${100%})[${content}]", { label: "rect", type: "function", info: "Draw rectangle" }),
		snippetCompletion("square(size: ${10pt})[${content}]", { label: "square", type: "function", info: "Draw square" }),
		snippetCompletion("circle(radius: ${10pt})[${content}]", { label: "circle", type: "function", info: "Draw circle" }),
		snippetCompletion("ellipse(width: ${20pt}, height: ${10pt})[${content}]", { label: "ellipse", type: "function", info: "Draw ellipse" }),
		snippetCompletion("line(length: ${100%})", { label: "line", type: "function", info: "Draw line" }),
		snippetCompletion("polygon(${vertices})", { label: "polygon", type: "function", info: "Draw polygon" }),
		snippetCompletion("path(${vertices})", { label: "path", type: "function", info: "Draw path" }),
		snippetCompletion("image(\"${path}\", width: ${100%})", { label: "image", type: "function", info: "Insert image" }),
		snippetCompletion("box[${content}]", { label: "box", type: "function", info: "Box inline content" }),
		snippetCompletion("block[${content}]", { label: "block", type: "function", info: "Block content" }),
		snippetCompletion("figure(${content}, caption: [${caption}])", { label: "figure", type: "function", info: "Figure with caption" }),
		snippetCompletion("text(size: ${11pt}, font: \"${Arial}\")[${content}]", { label: "text", type: "function", info: "Text styling" }),
		snippetCompletion("heading(level: ${1})[${title}]", { label: "heading", type: "function", info: "Heading" }),
		snippetCompletion("par[${content}]", { label: "par", type: "function", info: "Paragraph" }),
		snippetCompletion("list([${item}])", { label: "list", type: "function", info: "Bullet list" }),
		snippetCompletion("enum([${item}])", { label: "enum", type: "function", info: "Numbered list" }),
		snippetCompletion("terms([${term}], [${description}])", { label: "terms", type: "function", info: "Terms list" }),
		snippetCompletion("strong[${content}]", { label: "strong", type: "function", info: "Bold text" }),
		snippetCompletion("emph[${content}]", { label: "emph", type: "function", info: "Italic text" }),
		snippetCompletion("underline[${content}]", { label: "underline", type: "function", info: "Underline text" }),
		snippetCompletion("strike[${content}]", { label: "strike", type: "function", info: "Strikethrough text" }),
		snippetCompletion("overline[${content}]", { label: "overline", type: "function", info: "Overline text" }),
		snippetCompletion("sub[${content}]", { label: "sub", type: "function", info: "Subscript text" }),
		snippetCompletion("super[${content}]", { label: "super", type: "function", info: "Superscript text" }),
		snippetCompletion("raw(\"${code}\", block: ${true})", { label: "raw", type: "function", info: "Raw code block" }),
		snippetCompletion("link(\"${url}\")[${text}]", { label: "link", type: "function", info: "Hyperlink" }),
		snippetCompletion("ref(<${label}>)", { label: "ref", type: "function", info: "Reference" }),
		snippetCompletion("cite(<${label}>)", { label: "cite", type: "function", info: "Citation" }),
		snippetCompletion("bibliography(\"${file.bib}\")", { label: "bibliography", type: "function", info: "Bibliography" }),
		snippetCompletion("outline(title: [${Contents}])", { label: "outline", type: "function", info: "Table of contents" }),
		snippetCompletion("rgb(\"${#000000}\")", { label: "rgb", type: "function", info: "RGB Color" }),
		snippetCompletion("cmyk(${0%}, ${0%}, ${0%}, ${100%})", { label: "cmyk", type: "function", info: "CMYK Color" }),
		snippetCompletion("luma(${0%})", { label: "luma", type: "function", info: "Luma (Grayscale) Color" }),
		snippetCompletion("color", { label: "color", type: "variable" }),
		snippetCompletion("gradient", { label: "gradient", type: "variable" }),
		snippetCompletion("pattern(size: (${10pt}, ${10pt}))[${content}]", { label: "pattern", type: "function", info: "Fill pattern" }),
		snippetCompletion("type(${value})", { label: "type", type: "function", info: "Get type of value" }),
		snippetCompletion("repr(${value})", { label: "repr", type: "function", info: "String representation" }),
		snippetCompletion("str(${value})", { label: "str", type: "function", info: "Convert to string" }),
		snippetCompletion("int(${value})", { label: "int", type: "function", info: "Convert to integer" }),
		snippetCompletion("float(${value})", { label: "float", type: "function", info: "Convert to float" }),
		snippetCompletion("datetime(year: ${2024}, month: ${1}, day: ${1})", { label: "datetime", type: "function", info: "Date and time" }),
		snippetCompletion("math", { label: "math", type: "variable", info: "Math module" }),
		snippetCompletion("calc", { label: "calc", type: "variable", info: "Calc module" }),
		snippetCompletion("sys", { label: "sys", type: "variable", info: "System module" }),
		snippetCompletion("frac(${num}, ${denom})", { label: "frac", type: "function", info: "Fraction (Math)" }),
		snippetCompletion("binom(${n}, ${k})", { label: "binom", type: "function", info: "Binomial (Math)" }),
		snippetCompletion("mat(${1}, ${2}; ${3}, ${4})", { label: "mat", type: "function", info: "Matrix (Math)" }),
		snippetCompletion("vec(${1}, ${2})", { label: "vec", type: "function", info: "Vector (Math)" }),
		snippetCompletion("cases(${a}, ${b})", { label: "cases", type: "function", info: "Cases (Math)" }),
		snippetCompletion("sqrt(${x})", { label: "sqrt", type: "function", info: "Square root (Math)" }),
		snippetCompletion("root(${3}, ${x})", { label: "root", type: "function", info: "N-th root (Math)" }),
		snippetCompletion("abs(${x})", { label: "abs", type: "function", info: "Absolute value (Math)" }),
		snippetCompletion("norm(${x})", { label: "norm", type: "function", info: "Norm (Math)" }),
		snippetCompletion("floor(${x})", { label: "floor", type: "function", info: "Floor (Math)" }),
		snippetCompletion("ceil(${x})", { label: "ceil", type: "function", info: "Ceiling (Math)" }),
		snippetCompletion("round(${x})", { label: "round", type: "function", info: "Round (Math)" }),
		snippetCompletion("cancel(${x})", { label: "cancel", type: "function", info: "Cancel/strike (Math)" }),
		snippetCompletion("attach(${base}, t: ${top}, b: ${bottom})", { label: "attach", type: "function", info: "Attach scripts (Math)" }),
		snippetCompletion("scripts(${expr})", { label: "scripts", type: "function", info: "Scripts (Math)" }),
		snippetCompletion("limits(${expr})", { label: "limits", type: "function", info: "Limits (Math)" }),
		snippetCompletion("op(\"${name}\")", { label: "op", type: "function", info: "Operator (Math)" }),
		snippetCompletion("lr(${expr})", { label: "lr", type: "function", info: "Left/Right scales (Math)" }),
		snippetCompletion("mid(${|})", { label: "mid", type: "function", info: "Mid delimiter (Math)" })
	];

	function lspCompletions(context: CompletionContext) {
		if (isSlashPaletteOpen(context.state) || (context.view && isSourceHidden(context.view))) return null;
		return serverCompletionSource(context);
	}

	function typstCompletions(context: CompletionContext) {
		if (isSlashPaletteOpen(context.state) || (context.view && (isSourceHidden(context.view) || LSPPlugin.get(context.view)))) return null;
		let word = context.matchBefore(/[\w#]*/);
		if (!word || (word.from == word.to && !context.explicit)) return null;

		return {
			from: word.text.startsWith('#') ? word.from + 1 : word.from,
			options: typstOptions,
			validFor: /^[\w]*$/
		};
	}

	onMount(() => {
		const activeText = ytext ?? text;
		const activeProvider = awarenessProvider ?? provider;
		if (!activeText || !activeProvider) return;

		themeStore.subscribe(t => { currentTheme = t; })();
		darkModeStore.subscribe(d => { isDark = d; })();

		const typstLanguage = typst_lezer().language;

		const fileKind = editorFileKind(filePath, language);
		const isLatex = fileKind === 'latex';
		const isTypst = fileKind === 'typst';
		const commentMarker = commentMarkerFor(fileKind);
		const formatScope = filePath ? { project_id: page.params.id } : { document_id: page.params.id };
		let languageExtension: Extension = dataFileLanguage(fileKind);
		if (isTypst) languageExtension = [typstLanguage, typstBracketSettings(typstLanguage)];
		if (isLatex) languageExtension = [latexEditorExtensions(), latexPackageLoader()];
		loadSnippets();
		const completionSources = isTypst ? [snippetCompletions(fileKind), typstCompletions, lspCompletions] : [snippetCompletions(fileKind)];
		const completionExtensions = [autocompletion({ override: completionSources })];
		const slashExtensions = slash ? slashCommands({ fileKind, context: { ...slash, commentMarker } }) : [];

		state = EditorState.create({
			doc: activeText.toString(),
			extensions: [
				preferencesCompartment.of(editorPreferenceExtensions($editorSettingsStore)),
				lintGutter(),
				tooltipsInWorkArea,
				...searchExtensions(),
				editorKeybindExtension(commentMarker, isTypst, isLatex),
				isTypst ? formatScopeFacet.of(formatScope) : [],
				keymap.of([...searchKeymap.filter((binding) => binding.key !== 'Mod-f'), ...defaultKeymap, ...yUndoManagerKeymap, indentWithTab] as any),
				languageExtension,
				yCollab(activeText, activeProvider.awareness, undoManager ? { undoManager } : undefined),
				...completionExtensions,
				slashCompartment.of($editorSettingsStore.slashCommands ? slashExtensions : []),
				themeCompartment.of(editorTheme(currentTheme as any, isDark)),
				lspCompartment.of([]),
				...extensions,
				EditorView.theme({
					'&': { height: '100%' },
					'.cm-scroller': { overflow: 'auto' },
					'.cm-tooltip:not(.cm-lsp-hover-host)': { maxWidth: '500px' },
					'.cm-tooltip-hover:not(.cm-lsp-hover-host)': { maxHeight: '300px', overflow: 'auto' }
				}),
			],
		});

		view = new EditorView({
			state,
			parent: editorContainer,
		});
		
		editorViewStore.set(view);

		let slashEnabled = $editorSettingsStore.slashCommands;
		unsubscribePreferences = editorSettingsStore.subscribe((settings) => {
			const effects = [preferencesCompartment.reconfigure(editorPreferenceExtensions(settings))];
			if (settings.slashCommands !== slashEnabled) {
				slashEnabled = settings.slashCommands;
				effects.push(slashCompartment.reconfigure(slashEnabled ? slashExtensions : []));
			}
			view?.dispatch({ effects });
			loadEditorFont(settings.fontFamily).then(() => view?.requestMeasure());
		});

		let lastCompilerDiagnostics = '';
		unsubscribeErrors = editorErrors.subscribe((errors) => {
			if (view) {
				const docLen = view.state.doc.length;
				const safeDiagnostics = errors.filter(e => e.from != null && e.to != null).map(e => {
					let from = e.from as number;
					let to = e.to as number;
					if (from < 0) from = 0;
					if (to > docLen) to = docLen;
					if (from > to) from = to;
					return {
						from,
						to,
						severity: (e.severity.toLowerCase().includes('warning') ? 'warning' : 'error') as 'warning' | 'error',
						message: e.message
					};
				});
				const snapshot = JSON.stringify(safeDiagnostics);
				if (snapshot === lastCompilerDiagnostics) return;
				lastCompilerDiagnostics = snapshot;
				view.dispatch(setDiagnostics(view.state, safeDiagnostics));
			}
		});

		unsubscribeTheme = themeStore.subscribe((themeName) => {
			if (view) {
				view.dispatch({
					effects: themeCompartment.reconfigure(editorTheme(themeName as any, isDark))
				});
				currentTheme = themeName;
			}
		});

		unsubscribeCustomThemes = customThemesStore.subscribe(() => {
			if (view) {
				view.dispatch({
					effects: themeCompartment.reconfigure(editorTheme(currentTheme, isDark))
				});
			}
		});

		unsubscribeDark = darkModeStore.subscribe((dark) => {
			if (view) {
				view.dispatch({
					effects: themeCompartment.reconfigure(editorTheme(currentTheme as any, dark))
				});
				isDark = dark;
			}
		});
	});

	$effect(() => {
		const extension = lsp && lspPath && editorFileKind(filePath, language) === 'typst' ? lsp.plugin(lspPath) : [];
		view?.dispatch({ effects: lspCompartment.reconfigure(extension) });
	});

	onDestroy(() => {
		if (unsubscribeTheme) unsubscribeTheme();
		if (unsubscribeDark) unsubscribeDark();
		if (unsubscribeCustomThemes) unsubscribeCustomThemes();
		if (unsubscribeErrors) unsubscribeErrors();
		if (unsubscribePreferences) unsubscribePreferences();
		if (view) {
			view.destroy();
		}
		editorViewStore.set(null);
	});
</script>

<div class="h-full w-full overflow-hidden focus-within:ring-2 focus-within:ring-inset focus-within:ring-blue-500/20" bind:this={editorContainer}></div>
