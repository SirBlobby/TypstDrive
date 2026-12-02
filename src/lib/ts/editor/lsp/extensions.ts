import {
	serverCompletion,
	signatureHelp,
	renameKeymap,
	jumpToDefinitionKeymap,
	findReferencesKeymap
} from '@codemirror/lsp-client';
import { keymap } from '@codemirror/view';

export function typstLspExtensions() {
	return [
		serverCompletion(),
		signatureHelp(),
		keymap.of([...renameKeymap, ...jumpToDefinitionKeymap, ...findReferencesKeymap])
	];
}
