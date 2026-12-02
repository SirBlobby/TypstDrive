import type * as Y from 'yjs';

type Settings = Record<string, string>;

function replaceOrPrepend(text: Y.Text, rule: string, args: string) {
    const match = text.toString().match(new RegExp(`^#set\\s+${rule}\\s*\\(([^)]*)\\)`, 'm'));
    if (match && match.index !== undefined) {
        text.delete(match.index, match[0].length);
        text.insert(match.index, `#set ${rule}(${args})`);
    } else {
        text.insert(0, `#set ${rule}(${args})\n`);
    }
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

function readRule(content: string, rule: string): Settings {
    const match = content.match(new RegExp(`^#set\\s+${rule}\\s*\\(([^)]*)\\)`, 'm'));
    const settings: Settings = {};
    for (const argument of match ? match[1].split(',') : []) {
        const [name, ...valueParts] = argument.split(':').map((part) => part.trim());
        if (!name || valueParts.length === 0) continue;
        const value = valueParts.join(':').trim();
        settings[name] = value.startsWith('"') && value.endsWith('"') ? value.slice(1, -1) : value;
    }
    return settings;
}

export function readPageSettings(content: string): Settings {
    const settings = readRule(content, 'page');
    const documentSettings = readRule(content, 'document');
    if (documentSettings.title) settings.docTitle = documentSettings.title;
    if (documentSettings.author) settings.author = documentSettings.author;
    return settings;
}

export function setRuleArgument(text: Y.Text, rule: string, name: string, value: string) {
    const match = text.toString().match(new RegExp(`^#set\\s+${rule}\\s*\\(([^)]*)\\)`, 'm'));
    const currentArgs = match ? match[1] : '';
    const argumentPattern = new RegExp(`${name}\\s*:\\s*(?:\\([^)]*\\)|"[^"]*"|[^,)]+)`);
    const argument = `${name}: ${value}`;
    let args = argument;
    if (argumentPattern.test(currentArgs)) args = currentArgs.replace(argumentPattern, () => argument);
    else if (currentArgs.trim()) args = `${currentArgs}, ${argument}`;
    replaceOrPrepend(text, rule, args);
}
