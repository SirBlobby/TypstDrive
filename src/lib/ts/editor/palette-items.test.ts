import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { paletteItems } from './palette-items';
import type { ProjectFile } from '../drive/project-tree';
import type { SlashConfig } from './slash/slash-session';

const files: ProjectFile[] = [
    { id: 'main', path: 'main.typ', kind: 'text', mime_type: 'text/plain' },
    { id: 'chapter', path: 'chapters/intro.typ', kind: 'text', mime_type: 'text/plain' },
    { id: 'image', path: 'image.png', kind: 'image', mime_type: 'image/png' },
    { id: 'pdf', path: 'references/paper.pdf', kind: 'binary', mime_type: 'application/pdf' },
    { id: 'font', path: 'fonts/custom.otf', kind: 'binary', mime_type: 'font/otf' },
    { id: 'archive', path: 'assets/data.zip', kind: 'binary', mime_type: 'application/zip' },
    { id: 'folder', path: 'empty/.keep', kind: 'text', mime_type: 'text/plain' }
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
        assert.deepEqual(paletteItems(files, ['chapter'], config, '').map((item) => item.id), ['chapter', 'main', 'image', 'pdf', 'font', 'archive']);
        assert.deepEqual(paletteItems(files, [], config, 'chapters/intro').map((item) => item.id), ['chapter']);
        assert.deepEqual(paletteItems(files, [], config, 'main').map((item) => item.id), ['main']);
    });

    test('lists every file type without requiring an editable document', () => {
        assert.deepEqual(paletteItems(files, [], null, '').map((item) => item.id), ['main', 'chapter', 'image', 'pdf', 'font', 'archive']);
    });

    test('finds images, PDFs, fonts, and other assets by name and path', () => {
        for (const [query, id] of [['image.png', 'image'], ['references/paper', 'pdf'], ['custom.otf', 'font'], ['assets/data.zip', 'archive']]) {
            const items = paletteItems(files, [], null, query);
            assert.deepEqual(items.map((item) => item.id), [id]);
            assert.equal(items[0].kind, 'file');
        }
    });

    test('omits internal folder placeholders from file search', () => {
        assert.deepEqual(paletteItems(files, [], null, '.keep'), []);
    });
});
