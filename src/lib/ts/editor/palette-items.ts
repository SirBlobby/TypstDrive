import { isPlaceholder, type ProjectFile } from '../drive/project-tree';
import { fuzzyMatch } from './slash/fuzzy-match';
import { rankCommands } from './slash/slash-commands';
import type { SlashCommand } from './slash/slash-command-types';
import type { SlashConfig } from './slash/slash-session';

export type PaletteItem =
    | { kind: 'file'; id: string; file: ProjectFile }
    | { kind: 'command'; id: string; command: SlashCommand };

export function paletteItems(files: ProjectFile[], openTabs: string[], config: SlashConfig | null, query: string): PaletteItem[] {
    const q = query.trim();
    if (q.startsWith('/')) {
        if (!config) return [];
        return rankCommands(config.fileKind, config.context, q.slice(1).trimStart(), false).map(
            ({ command }) => ({ kind: 'command', id: command.id, command })
        );
    }

    const projectFiles = files.filter((file) => !isPlaceholder(file.path));
    if (!q) {
        const tabSet = new Set(openTabs);
        const recent = openTabs.map((id) => projectFiles.find((file) => file.id === id)).filter((file): file is ProjectFile => !!file);
        return [...recent, ...projectFiles.filter((file) => !tabSet.has(file.id))].map(
            (file) => ({ kind: 'file', id: file.id, file })
        );
    }
    return projectFiles
        .map((file) => ({ file, match: fuzzyMatch(q, file.path) }))
        .filter((result): result is { file: ProjectFile; match: NonNullable<ReturnType<typeof fuzzyMatch>> } => result.match !== null)
        .sort((a, b) => b.match.score - a.match.score)
        .map(({ file }) => ({ kind: 'file', id: file.id, file }));
}
