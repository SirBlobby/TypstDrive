import { writable } from 'svelte/store';
import { isMinimapSize, type MinimapSize } from './minimap/minimap-sizes';

export type ErrorBarMode = 'compact' | 'details' | 'hidden';
export type KeybindMode = 'default' | 'vim' | 'emacs';

export interface EditorSettings {
    fontSize: number;
    fontFamily: string;
    spellCheck: boolean;
    spellCheckLanguage: string;
    lineNumbers: boolean;
    minimap: boolean;
    minimapSize: MinimapSize;
    multipleTabs: boolean;
    restoreTabs: boolean;
    maxTabs: number;
    wordWrap: boolean;
    indentSize: number;
    autoCloseBrackets: boolean;
    slashCommands: boolean;
    formatOnSave: boolean;
    grammarCheck: boolean;
    writingGoals: boolean;
    previewSync: boolean;
    typeInPreview: boolean;
    errorBar: ErrorBarMode;
    keybindMode: KeybindMode;
}

export const MIN_FONT_SIZE = 10;
export const MAX_FONT_SIZE = 28;

export const indentSizeOptions = [2, 4];

export const maxTabOptions = [
    { value: 0, label: 'No limit' },
    { value: 5, label: '5 tabs' },
    { value: 10, label: '10 tabs' },
    { value: 20, label: '20 tabs' }
];

export const errorBarOptions: { value: ErrorBarMode; label: string }[] = [
    { value: 'compact', label: 'One line' },
    { value: 'details', label: 'With details' },
    { value: 'hidden', label: 'Hidden' }
];

export const keybindModeOptions: { value: KeybindMode; label: string }[] = [
    { value: 'default', label: 'Normal' },
    { value: 'vim', label: 'Vim' },
    { value: 'emacs', label: 'Emacs' }
];

export const spellCheckLanguages = [
    { code: 'en-US', label: 'English (US)' },
    { code: 'en-GB', label: 'English (UK)' },
    { code: 'es', label: 'Spanish' },
    { code: 'fr', label: 'French' },
    { code: 'de', label: 'German' },
    { code: 'it', label: 'Italian' },
    { code: 'pt', label: 'Portuguese' },
    { code: 'nl', label: 'Dutch' }
];

export const defaultEditorSettings: EditorSettings = {
    fontSize: 14,
    fontFamily: 'System monospace',
    spellCheck: false,
    spellCheckLanguage: 'en-US',
    lineNumbers: true,
    minimap: false,
    minimapSize: 'medium',
    multipleTabs: true,
    restoreTabs: true,
    maxTabs: 0,
    wordWrap: true,
    indentSize: 2,
    autoCloseBrackets: true,
    slashCommands: true,
    formatOnSave: false,
    grammarCheck: false,
    writingGoals: false,
    previewSync: true,
    typeInPreview: true,
    errorBar: 'compact',
    keybindMode: 'default'
};

const STORAGE_KEY = 'editor-settings';

function clampFontSize(size: number) {
    if (!Number.isFinite(size)) return defaultEditorSettings.fontSize;
    return Math.min(MAX_FONT_SIZE, Math.max(MIN_FONT_SIZE, Math.round(size)));
}

function allowedOr<Value>(value: Value, allowed: Value[], fallback: Value) {
    return allowed.includes(value) ? value : fallback;
}

function validSettings(settings: EditorSettings): EditorSettings {
    return {
        ...settings,
        fontSize: clampFontSize(Number(settings.fontSize)),
        minimapSize: isMinimapSize(settings.minimapSize) ? settings.minimapSize : defaultEditorSettings.minimapSize,
        maxTabs: allowedOr(Number(settings.maxTabs), maxTabOptions.map((option) => option.value), defaultEditorSettings.maxTabs),
        indentSize: allowedOr(Number(settings.indentSize), indentSizeOptions, defaultEditorSettings.indentSize),
        errorBar: allowedOr(settings.errorBar, errorBarOptions.map((option) => option.value), defaultEditorSettings.errorBar),
        keybindMode: allowedOr(settings.keybindMode, keybindModeOptions.map((option) => option.value), defaultEditorSettings.keybindMode)
    };
}

function loadSaved(): EditorSettings {
    if (typeof window === 'undefined') return defaultEditorSettings;
    try {
        const saved = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? '{}');
        return validSettings({ ...defaultEditorSettings, ...saved });
    } catch {
        return defaultEditorSettings;
    }
}

export const editorSettingsStore = writable<EditorSettings>(loadSaved());

if (typeof window !== 'undefined') {
    editorSettingsStore.subscribe((settings) => {
        try {
            localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
        } catch {}
    });
}

export function updateEditorSettings(changes: Partial<EditorSettings>) {
    editorSettingsStore.update((settings) => validSettings({ ...settings, ...changes }));
}
