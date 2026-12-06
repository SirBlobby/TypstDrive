import { isPlaceholder, type ProjectFile } from '../drive/project-tree';
import { fuzzyMatch } from './slash/fuzzy-match';
import { rankCommands } from './slash/slash-commands';
import type { SlashCommand } from './slash/slash-command-types';
import type { SlashConfig } from './slash/slash-session';

export type PaletteItem =
    | { kind: 'file'; id: string; file: ProjectFile }
    | { kind: 'command'; id: string; command: SlashCommand };

export type PaletteTab = 'all' | 'files' | 'commands' | 'text';

export const PALETTE_TABS: PaletteTab[] = ['all', 'files', 'commands', 'text'];

export function nextPaletteTab(tab: PaletteTab, step: 1 | -1): PaletteTab {
    const index = PALETTE_TABS.indexOf(tab);
    return PALETTE_TABS[(index + step + PALETTE_TABS.length) % PALETTE_TABS.length];
}

export interface PaletteSection {
    title: 'Recently opened' | 'Files' | 'Commands';
    items: PaletteItem[];
    total: number;
}

export const ALL_TAB_GROUP_LIMIT = 5;

export function parsePaletteInput(tab: PaletteTab, raw: string): { tab: PaletteTab; query: string } {
    if (raw.startsWith('/') && tab !== 'text') return { tab: 'commands', query: raw.slice(1) };
    return { tab, query: raw };
}

function fileItems(files: ProjectFile[], recent: string[], query: string): PaletteItem[] {
    const projectFiles = files.filter((file) => !isPlaceholder(file.path));
    const q = query.trim();
    if (!q) {
        const byId = new Map(projectFiles.map((file) => [file.id, file]));
        const first = recent.map((id) => byId.get(id)).filter((file): file is ProjectFile => !!file);
        const firstIds = new Set(first.map((file) => file.id));
        return [...first, ...projectFiles.filter((file) => !firstIds.has(file.id))].map((file) => ({ kind: 'file', id: file.id, file }));
    }
    return projectFiles
        .map((file) => ({ file, match: fuzzyMatch(q, file.path) }))
        .filter((result): result is { file: ProjectFile; match: NonNullable<ReturnType<typeof fuzzyMatch>> } => result.match !== null)
        .sort((a, b) => b.match.score - a.match.score)
        .map(({ file }) => ({ kind: 'file', id: file.id, file }));
}

function commandItems(config: SlashConfig, query: string): PaletteItem[] {
    return rankCommands(config.fileKind, config.context, query.trim(), false).map(
        ({ command }) => ({ kind: 'command', id: command.id, command })
    );
}

export function paletteSections(tab: PaletteTab, files: ProjectFile[], recent: string[], config: SlashConfig | null, query: string, openTabs: string[] = []): PaletteSection[] {
    if (tab === 'text') return [];
    if (tab === 'commands') {
        if (!config) return [];
        const items = commandItems(config, query);
        return [{ title: 'Commands', items, total: items.length }];
    }
    if (!query.trim()) {
        if (tab === 'files') {
            const found = fileItems(files, [...new Set([...openTabs, ...recent])], '');
            return [{ title: 'Files', items: found, total: found.length }];
        }
        const known = new Set(files.filter((file) => !isPlaceholder(file.path)).map((file) => file.id));
        const ids = [...new Set([...recent, ...openTabs])].filter((id) => known.has(id));
        const found = fileItems(files, ids, '').slice(0, ids.length);
        return found.length ? [{ title: 'Recently opened', items: found, total: found.length }] : [];
    }
    const found = fileItems(files, recent, query);
    if (tab === 'files') return [{ title: 'Files', items: found, total: found.length }];

    const sections: PaletteSection[] = [];
    if (found.length) sections.push({ title: 'Files', items: found.slice(0, ALL_TAB_GROUP_LIMIT), total: found.length });
    const commands = config ? commandItems(config, query) : [];
    if (commands.length) sections.push({ title: 'Commands', items: commands.slice(0, ALL_TAB_GROUP_LIMIT), total: commands.length });
    return sections;
}
