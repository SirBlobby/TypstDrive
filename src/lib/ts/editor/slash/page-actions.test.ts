import { test } from 'node:test';
import assert from 'node:assert/strict';
import { buildPageActions, registerPageActions, type PageActionHandlers } from './page-actions';
import { rankCommands } from './slash-commands';
import type { SlashContext } from './slash-command-types';

const handlers: PageActionHandlers = {
    sourceLabel: 'Source',
    canEdit: true,
    isLatex: false,
    exportAs: () => {},
    exportConverted: () => {},
    print: () => {}
};
const context: SlashContext = { insertDialogs: true, embedDocuments: false, canComment: true, commentMarker: '//' };

test('Find in Files is discoverable and opens project search in every editor language', () => {
    let opened = 0;
    const unregister = registerPageActions(buildPageActions({ ...handlers, openFindInFiles: () => opened++ }));
    try {
        for (const fileKind of ['typst', 'latex', 'plain'] as const) {
            const result = rankCommands(fileKind, context, 'find in files', false).find(({ command }) => command.id === 'find-in-files');
            assert.ok(result, `Find in Files is missing for ${fileKind}`);
            result.command.run(undefined as never, context);
        }
        assert.equal(opened, 3);
    } finally {
        unregister();
    }
});

test('project search can be found by search keywords', () => {
    const unregister = registerPageActions(buildPageActions({ ...handlers, openFindInFiles: () => {} }));
    try {
        for (const query of ['project search', 'all files']) {
            assert.ok(rankCommands('typst', context, query, false).some(({ command }) => command.id === 'find-in-files'));
        }
    } finally {
        unregister();
    }
});

test('Find in Files is absent on pages without a project search handler', () => {
    assert.ok(!buildPageActions(handlers).some((command) => command.id === 'find-in-files'));
});
