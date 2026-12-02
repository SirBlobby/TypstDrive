import {
	serverCompletion,
	signatureHelp,
	hoverTooltips,
	renameKeymap,
	jumpToDefinitionKeymap,
	findReferencesKeymap
} from '@codemirror/lsp-client';
import { keymap } from '@codemirror/view';

export function typstLspExtensions() {
	return [
		serverCompletion(),
		signatureHelp(),
		hoverTooltips(),
		keymap.of([...renameKeymap, ...jumpToDefinitionKeymap, ...findReferencesKeymap])
	];
}
