import type { SlashCommand } from '../slash/slash-command-types';
import { insertMathTemplate, mathTemplates, type QuickAddLanguage } from './math-templates';
import { blocksFor, describeSize, insertSizedBlock, sizedMatches } from './sized-blocks';

const LISTED_ELSEWHERE = new Set(['table', 'list', 'numbered']);

export function mathTemplateCommands(language: QuickAddLanguage): SlashCommand[] {
    return mathTemplates.map((template) => ({
        id: `math-${template.id}`,
        label: template.label,
        description: template.preview,
        icon: 'mdi:sigma',
        group: 'Math',
        keywords: template.keywords,
        run: (view) => insertMathTemplate(view, template, language)
    }));
}

export function sizedDefaultCommands(language: QuickAddLanguage): SlashCommand[] {
    return blocksFor(language)
        .filter((block) => !LISTED_ELSEWHERE.has(block.id))
        .map((block) => ({
            id: `sized-${block.id}`,
            label: block.label,
            description: `${describeSize(block, block.defaultSize)}, or type /${block.word} ${block.twoDimensional ? '3x3' : '4'}`,
            icon: block.icon,
            group: block.inMathPanel ? 'Math' : 'Layout',
            keywords: [block.word, ...block.keywords],
            run: (view) => insertSizedBlock(view, block, block.defaultSize, language)
        }));
}

export function sizedQueryCommands(language: QuickAddLanguage, query: string): SlashCommand[] {
    return sizedMatches(language, query).map(({ block, size }) => ({
        id: `sized-${block.id}-${size.rows}x${size.columns}`,
        label: `${block.label}, ${describeSize(block, size)}`,
        description: 'Press Enter to insert',
        icon: block.icon,
        group: block.inMathPanel ? 'Math' : 'Insert',
        keywords: [],
        run: (view) => insertSizedBlock(view, block, size, language)
    }));
}
