import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { get } from 'svelte/store';
import { closePalette, openFilePalette, openTextSearch, paletteFocusStore, paletteOpenStore, paletteTabStore, replaceOpenStore } from './palette';

describe('palette shortcut', () => {
    test('opens on the All tab and switches to Files when pressed again', () => {
        closePalette();
        openFilePalette();
        assert.equal(get(paletteOpenStore), true);
        assert.equal(get(paletteTabStore), 'all');
        openFilePalette();
        assert.equal(get(paletteTabStore), 'files');
        closePalette();
        openFilePalette();
        assert.equal(get(paletteTabStore), 'all');
    });
});

describe('text search shortcuts', () => {
    test('Find in Files opens the Text tab without Replace and focuses the search field', () => {
        closePalette();
        openTextSearch(false);
        assert.equal(get(paletteOpenStore), true);
        assert.equal(get(paletteTabStore), 'text');
        assert.equal(get(replaceOpenStore), false);
        assert.equal(get(paletteFocusStore).target, 'search');
    });

    test('Replace in Files opens Replace and focuses its field, also when already open', () => {
        closePalette();
        openFilePalette();
        const before = get(paletteFocusStore).seq;
        openTextSearch(true);
        assert.equal(get(paletteTabStore), 'text');
        assert.equal(get(replaceOpenStore), true);
        assert.equal(get(paletteFocusStore).target, 'replace');
        assert.ok(get(paletteFocusStore).seq > before);
        closePalette();
    });
});
