import { get } from 'svelte/store';
import { openFind, openReplace } from '../insert';
import { pageActionsStore } from './page-actions';
import { toggleLineComment } from '../line-comments';
import { startCommentOnSelection } from '../../review/comments';
import type { EditorFileKind } from '../file-kind';
import { bestMatch } from './fuzzy-match';
import { latexSlashCommands } from './latex-slash-commands';
import { slashGroupOrder, type SlashCommand, type SlashContext } from './slash-command-types';
import { typstSlashCommands } from './typst-slash-commands';
import { mathTemplateCommands, sizedDefaultCommands, sizedQueryCommands } from '../quick-add/quick-add-commands';
import type { QuickAddLanguage } from '../quick-add/math-templates';
import { insertSnippet, snippetsFor } from '../snippets';

export interface RankedCommand {
    command: SlashCommand;
    matchedIndexes: number[];
}

const sharedCommands: SlashCommand[] = [
    {
        id: 'add-comment',
        label: 'Comment',
        description: 'Start a comment thread',
        icon: 'mdi:comment-plus-outline',
        group: 'Review',
        keywords: ['discuss', 'note', 'review'],
        shortcut: 'addComment',
        isAvailable: (context) => context.canComment,
        run: () => startCommentOnSelection()
    },
    {
        id: 'toggle-line-comment',
        label: 'Toggle line comment',
        description: 'Hide this line from the output',
        icon: 'mdi:comment-off-outline',
        group: 'Tools',
        keywords: ['comment out', 'disable'],
        shortcut: 'toggleComment',
        isAvailable: (context) => context.commentMarker !== null,
        run: (view, context) => toggleLineComment(view, context.commentMarker)
    },
    { id: 'find', label: 'Find', description: 'Search this file', icon: 'mdi:magnify', group: 'Tools', keywords: ['search'], shortcut: 'find', run: openFind },
    { id: 'replace', label: 'Find and replace', description: 'Replace text in this file', icon: 'mdi:find-replace', group: 'Tools', keywords: ['search', 'substitute'], shortcut: 'replace', run: openReplace }
];

const selectionCommandIds = new Set([
    'heading-1', 'heading-2', 'heading-3', 'normal-text', 'section', 'subsection', 'subsubsection',
    'bold', 'italic', 'underline', 'strike', 'highlight', 'inline-code', 'code-block', 'verbatim', 'quote',
    'bullet-list', 'numbered-list', 'term-list', 'link', 'footnote', 'citation', 'label', 'reference',
    'inline-math', 'block-math', 'equation', 'add-comment', 'toggle-line-comment'
]);

function quickAddLanguage(fileKind: EditorFileKind): QuickAddLanguage | null {
    return fileKind === 'typst' || fileKind === 'latex' ? fileKind : null;
}

function snippetCommands(fileKind: EditorFileKind): SlashCommand[] {
    return snippetsFor(fileKind).map((entry) => ({
        id: `snippet-${entry.id}`,
        label: entry.name,
        description: entry.owner_name ? `${entry.shortcut} from ${entry.owner_name}` : entry.shortcut,
        icon: 'mdi:text-box-plus-outline',
        group: 'Snippets',
        keywords: [entry.shortcut],
        run: (view) => insertSnippet(view, entry.body)
    }));
}

function commandsFor(fileKind: EditorFileKind) {
    const general = [...snippetCommands(fileKind), ...sharedCommands, ...get(pageActionsStore)];
    const language = quickAddLanguage(fileKind);
    if (!language) return general;
    const ownCommands = language === 'typst' ? typstSlashCommands : latexSlashCommands;
    return [...ownCommands, ...mathTemplateCommands(language), ...sizedDefaultCommands(language), ...general];
}

function isSelectionCommand(command: SlashCommand) {
    return selectionCommandIds.has(command.id) || command.id.startsWith('math-');
}

function groupRank(command: SlashCommand) {
    return slashGroupOrder.indexOf(command.group);
}

export function rankCommands(fileKind: EditorFileKind, context: SlashContext, query: string, forSelection: boolean): RankedCommand[] {
    const available = commandsFor(fileKind).filter(
        (command) => (command.isAvailable?.(context) ?? true) && (!forSelection || isSelectionCommand(command))
    );
    if (!query) {
        return available
            .map((command, index) => ({ command, index }))
            .sort((first, second) => groupRank(first.command) - groupRank(second.command) || first.index - second.index)
            .map(({ command }) => ({ command, matchedIndexes: [] }));
    }
    const language = quickAddLanguage(fileKind);
    const sized = language && !forSelection ? sizedQueryCommands(language, query).map((command) => ({ command, matchedIndexes: [] })) : [];
    const text = query.trim();
    if (!text) return sized;
    const ranked: (RankedCommand & { score: number })[] = [];
    for (const command of available) {
        const match = bestMatch(text, command.label, command.keywords);
        if (match) ranked.push({ command, score: match.score, matchedIndexes: match.matchedIndexes });
    }
    return [...sized, ...ranked.sort((first, second) => second.score - first.score)];
}
