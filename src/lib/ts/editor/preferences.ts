import { EditorState, type Extension } from '@codemirror/state';
import { EditorView, lineNumbers } from '@codemirror/view';
import { indentUnit } from '@codemirror/language';
import { bracketExtensions } from './brackets';
import { minimap } from './minimap';
import { findEditorFont } from './fonts';
import { spellCheckExtension } from './spellcheck';
import { grammarCheckExtension } from './grammar/grammar-check';
import type { EditorSettings } from './settings';
import { vim } from '@replit/codemirror-vim';
import { emacs } from '@replit/codemirror-emacs';

export function editorPreferenceExtensions(settings: EditorSettings): Extension {
    const font = findEditorFont(settings.fontFamily);

    let keybindMode: Extension = [];
    switch (settings.keybindMode) {
        case 'vim':
            keybindMode = vim();
            break;
        case 'emacs':
            keybindMode = emacs();
            break;
    }

    return [
        keybindMode,
        settings.lineNumbers ? lineNumbers() : [],
        settings.minimap ? minimap(settings.minimapSize) : [],
        spellCheckExtension(settings.spellCheck, settings.spellCheckLanguage),
        grammarCheckExtension(settings.grammarCheck, settings.spellCheckLanguage),
        settings.wordWrap ? EditorView.lineWrapping : [],
        settings.autoCloseBrackets ? bracketExtensions : [],
        indentUnit.of(' '.repeat(settings.indentSize)),
        EditorState.tabSize.of(settings.indentSize),
        EditorView.theme({
            '&': { fontSize: `${settings.fontSize}px` },
            '.cm-scroller, .cm-content, .cm-gutters': { fontFamily: font.stack }
        })
    ];
}
