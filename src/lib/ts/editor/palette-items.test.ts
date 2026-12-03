import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { ALL_TAB_GROUP_LIMIT, nextPaletteTab, PALETTE_TABS, paletteSections, parsePaletteInput, type PaletteTab } from './palette-items';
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

function ids(tab: PaletteTab, query: string, recent: string[] = [], slash: SlashConfig | null = config, openTabs: string[] = []) {
    return paletteSections(tab, files, recent, slash, query, openTabs).flatMap((section) => section.items.map((item) => item.id));
}

describe('palette input', () => {
    test('slash switches to commands and drops the slash', () => {
        assert.deepEqual(parsePaletteInput('all', '/bo'), { tab: 'commands', query: 'bo' });
        assert.deepEqual(parsePaletteInput('files', '/'), { tab: 'commands', query: '' });
        assert.deepEqual(parsePaletteInput('files', 'bo'), { tab: 'files', query: 'bo' });
    });

    test('in the Text tab a slash is search text', () => {
        assert.deepEqual(parsePaletteInput('text', '/bo'), { tab: 'text', query: '/bo' });
    });

    test('Tab cycles through all four tabs', () => {
        assert.deepEqual(PALETTE_TABS, ['all', 'files', 'commands', 'text']);
        assert.equal(nextPaletteTab('text', 1), 'all');
        assert.equal(nextPaletteTab('all', -1), 'text');
        assert.equal(nextPaletteTab('files', 1), 'commands');
    });

    test('the Text tab has no list sections of its own', () => {
        assert.deepEqual(paletteSections('text', files, [], config, 'main'), []);
    });
});

describe('commands tab', () => {
    test('shows the editor commands and filters them without a slash', () => {
        const all = ids('commands', '');
        for (const id of ['bold', 'heading-1', 'table', 'find', 'add-comment']) assert.ok(all.includes(id));
        assert.deepEqual(ids('commands', 'bold'), ['bold']);
        assert.deepEqual(ids('commands', 'strong'), ['bold']);
        assert.equal(paletteSections('commands', files, [], config, 'bold')[0].title, 'Commands');
    });

    test('commands respect the active language and capabilities', () => {
        const latex = ids('commands', '', [], { ...config, fileKind: 'latex' });
        assert.ok(latex.includes('section'));
        assert.ok(!latex.includes('heading-1'));
        const restricted = ids('commands', '', [], { ...config, context: { ...config.context, canComment: false, insertDialogs: false } });
        assert.ok(!restricted.includes('add-comment'));
        assert.ok(!restricted.includes('symbol'));
        assert.deepEqual(paletteSections('commands', files, [], null, 'bold'), []);
    });
});

describe('files tab', () => {
    test('lists every file type with open tabs, then recently opened files first', () => {
        assert.deepEqual(ids('files', '', ['chapter']), ['chapter', 'main', 'image', 'pdf', 'font', 'archive']);
        assert.deepEqual(ids('files', '', ['chapter'], config, ['pdf']), ['pdf', 'chapter', 'main', 'image', 'font', 'archive']);
        assert.deepEqual(ids('files', '', [], null), ['main', 'chapter', 'image', 'pdf', 'font', 'archive']);
        assert.equal(paletteSections('files', files, [], config, '')[0].title, 'Files');
    });

    test('finds images, PDFs, fonts, and other assets by name and path', () => {
        for (const [query, id] of [['image.png', 'image'], ['references/paper', 'pdf'], ['custom.otf', 'font'], ['assets/data.zip', 'archive'], ['chapters/intro', 'chapter']]) {
            assert.equal(ids('files', query)[0], id);
        }
    });

    test('omits internal folder placeholders', () => {
        assert.ok(!ids('files', '').includes('folder'));
        assert.ok(!ids('files', 'keep').includes('folder'));
    });
});

describe('all tab', () => {
    test('empty query shows only recently opened files and open tabs', () => {
        const sections = paletteSections('all', files, ['chapter'], config, '', ['image']);
        assert.deepEqual(sections.map((section) => section.title), ['Recently opened']);
        assert.deepEqual(sections[0].items.map((item) => item.id), ['chapter', 'image']);
        assert.deepEqual(paletteSections('all', files, [], config, '', []), []);
    });

    test('groups files before commands, caps each group and omits empty ones', () => {
        const mixed = paletteSections('all', files, [], config, 'table');
        assert.deepEqual(mixed.map((section) => section.title), ['Commands']);
        const many = paletteSections('all', files, [], config, 'b');
        const commands = many.find((section) => section.title === 'Commands')!;
        assert.ok(commands.items.length <= ALL_TAB_GROUP_LIMIT);
        assert.ok(commands.total > ALL_TAB_GROUP_LIMIT);
        assert.equal(paletteSections('all', files, [], config, 'intro')[0].title, 'Files');
    });
});
