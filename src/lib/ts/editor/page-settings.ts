import type * as Y from 'yjs';
import { applyEdit, replaceArgumentsEdit, ruleSettings } from './set-rules';

export { setRuleArgument } from './set-rules';

type Settings = Record<string, string>;

function replaceOrPrepend(text: Y.Text, rule: string, args: string) {
    applyEdit(text, replaceArgumentsEdit(text.toString(), rule, args));
}

function joinSettings(settings: Settings) {
    return Object.entries(settings)
        .map(([name, value]) => `${name}: ${value}`)
        .join(', ');
}

export function applyPageSettings(text: Y.Text, pageSettings: Settings, documentSettings: Settings) {
    if (Object.keys(pageSettings).length > 0) replaceOrPrepend(text, 'page', joinSettings(pageSettings));
    if (Object.keys(documentSettings).length > 0) replaceOrPrepend(text, 'document', joinSettings(documentSettings));
}

export function readPageSettings(content: string): Settings {
    const settings = ruleSettings(content, 'page');
    const documentSettings = ruleSettings(content, 'document');
    if (documentSettings.title) settings.docTitle = documentSettings.title;
    if (documentSettings.author) settings.author = documentSettings.author;
    return settings;
}
