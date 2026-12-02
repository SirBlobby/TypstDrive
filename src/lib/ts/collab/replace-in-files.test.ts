import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import * as Y from 'yjs';
import { applyReplacements, captureTargets } from './replace-in-files';
import { buildMatcher, replacementAt, type FindOptions, type TextMatch } from '../editor/find-in-files';

const m = (from: number, to: number, text: string): TextMatch => ({ from, to, text, line: 1, lineText: '', column: from });

function at(query: string, replace: string, options: Partial<FindOptions> = {}) {
    const matcher = buildMatcher({ query, matchCase: false, wholeWord: false, regex: false, ...options });
    assert.ok(matcher?.ok);
    return (current: string, from: number) => replacementAt(current, matcher.regex, from, replace, !!options.regex);
}

function setup(content: string) {
    const doc = new Y.Doc();
    const text = doc.getText('t');
    text.insert(0, content);
    return { doc, text };
}

describe('replace in files', () => {
    test('replaces captured matches', () => {
        const { text } = setup('a cat and a cat');
        const targets = captureTargets(text, [m(2, 5, 'cat'), m(12, 15, 'cat')]);
        assert.deepEqual(applyReplacements(text, targets, at('cat', 'dog')), { replaced: 2, skipped: 0 });
        assert.equal(text.toString(), 'a dog and a dog');
    });

    test('expands regex replacements against the current text', () => {
        const { text } = setup('Cat cat');
        applyReplacements(text, captureTargets(text, [m(0, 3, 'Cat'), m(4, 7, 'cat')]), at('(c)at', '$1AT', { regex: true }));
        assert.equal(text.toString(), 'CAT cAT');
    });

    test('follows text inserted before a match', () => {
        const { text } = setup('a cat');
        const targets = captureTargets(text, [m(2, 5, 'cat')]);
        text.insert(0, 'well, ');
        assert.deepEqual(applyReplacements(text, targets, at('cat', 'dog')), { replaced: 1, skipped: 0 });
        assert.equal(text.toString(), 'well, a dog');
    });

    test('does not swallow text typed right after a match', () => {
        const { text } = setup('a cat');
        const targets = captureTargets(text, [m(2, 5, 'cat')]);
        text.insert(5, 's');
        assert.deepEqual(applyReplacements(text, targets, at('cat', 'dog')), { replaced: 1, skipped: 0 });
        assert.equal(text.toString(), 'a dogs');
    });

    test('skips a match that no longer matches the query after an edit next to it', () => {
        const { text } = setup('a cat');
        const targets = captureTargets(text, [m(2, 5, 'cat')]);
        text.insert(5, 's');
        assert.deepEqual(applyReplacements(text, targets, at('cat', 'dog', { wholeWord: true })), { replaced: 0, skipped: 1 });
        assert.equal(text.toString(), 'a cats');
    });

    test('skips a match whose text was changed meanwhile', () => {
        const { text } = setup('a cat and a cat');
        const targets = captureTargets(text, [m(2, 5, 'cat'), m(12, 15, 'cat')]);
        text.delete(12, 3);
        text.insert(12, 'cab');
        assert.deepEqual(applyReplacements(text, targets, at('cat', 'dog')), { replaced: 1, skipped: 1 });
        assert.equal(text.toString(), 'a dog and a cab');
    });

    test('skips a match that was deleted meanwhile', () => {
        const { text } = setup('a cat and a cat');
        const targets = captureTargets(text, [m(2, 5, 'cat'), m(12, 15, 'cat')]);
        text.delete(9, 6);
        assert.deepEqual(applyReplacements(text, targets, at('cat', 'dog')), { replaced: 1, skipped: 1 });
        assert.equal(text.toString(), 'a dog and');
    });

    test('a remote edit between search and replace is respected', () => {
        const { doc, text } = setup('a cat and a cat');
        const remote = new Y.Doc();
        Y.applyUpdate(remote, Y.encodeStateAsUpdate(doc));
        const targets = captureTargets(text, [m(2, 5, 'cat'), m(12, 15, 'cat')]);
        remote.getText('t').insert(0, 'so, ');
        Y.applyUpdate(doc, Y.encodeStateAsUpdate(remote));
        assert.deepEqual(applyReplacements(text, targets, at('cat', 'dog')), { replaced: 2, skipped: 0 });
        assert.equal(text.toString(), 'so, a dog and a dog');
    });

    test('one undo step reverts all replacements in a file', () => {
        const { text } = setup('cat cat');
        const undo = new Y.UndoManager(text);
        applyReplacements(text, captureTargets(text, [m(0, 3, 'cat'), m(4, 7, 'cat')]), at('cat', 'dog'));
        assert.equal(text.toString(), 'dog dog');
        undo.undo();
        assert.equal(text.toString(), 'cat cat');
    });
});
