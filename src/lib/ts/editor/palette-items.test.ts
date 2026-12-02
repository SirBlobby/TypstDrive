import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { paletteItems } from './palette-items';
import type { ProjectFile } from '../drive/project-tree';
import type { SlashConfig } from './slash/slash-session';

const files: ProjectFile[] = [
    { id: 'main', path: 'main.typ', kind: 'text', mime_type: 'text/plain' },
    { id: 'chapter', path: 'chapters/intro.typ', kind: 'text', mime_type: 'text/plain' },
    { id: 'image', path: 'image.png', kind: 'image', mime_type: 'image/png' }
];
const config: SlashConfig = {
    fileKind: 'typst',
    context: { insertDialogs: true, embedDocuments: false, canComment: true, commentMarker: '//' }
};

describe('file switcher slash commands', () => {
    test('slash shows the editor commands instead of searching filenames', () => {
        const items = paletteItems(files, [], config, '/');
        assert.ok(items.every((item) => item.kind === 'command'));
        for (const id of ['bold', 'heading-1', 'table', 'find', 'add-comment']) assert.ok(items.some((item) => item.id === id));
    });

    test('text after slash filters command labels and keywords', () => {
        assert.deepEqual(paletteItems(files, [], config, '/bold').map((item) => item.id), ['bold']);
        assert.deepEqual(paletteItems(files, [], config, '/strong').map((item) => item.id), ['bold']);
    });

    test('commands respect the active language and capabilities', () => {
        const latex = paletteItems(files, [], { ...config, fileKind: 'latex' }, '/');
        assert.ok(latex.some((item) => item.id === 'section'));
        assert.ok(!latex.some((item) => item.id === 'heading-1'));
        const restricted = paletteItems(files, [], { ...config, context: { ...config.context, canComment: false, insertDialogs: false } }, '/');
        assert.ok(!restricted.some((item) => item.id === 'add-comment'));
        assert.ok(!restricted.some((item) => item.id === 'symbol'));
        assert.deepEqual(paletteItems(files, [], null, '/'), []);
    });

    test('ordinary input still switches files with open tabs first', () => {
        assert.deepEqual(paletteItems(files, ['chapter'], config, '').map((item) => item.id), ['chapter', 'main']);
        assert.deepEqual(paletteItems(files, [], config, 'chapters/intro').map((item) => item.id), ['chapter']);
        assert.deepEqual(paletteItems(files, [], config, 'main').map((item) => item.id), ['main']);
    });
});
