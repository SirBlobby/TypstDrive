import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { ruleSettings, setArgumentEdit, type TextEdit } from './set-rules';

function applied(source: string, edit: TextEdit) {
    return source.slice(0, edit.start) + edit.insert + source.slice(edit.end);
}

function setFont(source: string, font: string) {
    return applied(source, setArgumentEdit(source, 'text', 'font', `"${font}"`));
}

describe('set rule arguments', () => {
    test('replaces a font list with one font and keeps the rest of the rule', () => {
        const source = '#set text(\n  font: ("New Computer Modern", "Times New Roman", "Liberation Serif", "Libertinus Serif"),\n  size: 10pt,\n  lang: "en",\n)\n\nBody';
        assert.equal(setFont(source, 'Montserrat'), '#set text(\n  font: "Montserrat",\n  size: 10pt,\n  lang: "en",\n)\n\nBody');
    });

    test('replaces a single font on one line', () => {
        assert.equal(setFont('#set text(font: "Inter", size: 11pt)', 'Lora'), '#set text(font: "Lora", size: 11pt)');
    });

    test('adds the font to a rule without one', () => {
        assert.equal(setFont('#set text(size: 11pt)', 'Lora'), '#set text(size: 11pt, font: "Lora")');
        assert.equal(setFont('#set text()', 'Lora'), '#set text(font: "Lora")');
    });

    test('adds the font on its own line in a rule spread over lines', () => {
        assert.equal(setFont('#set text(\n  size: 10pt,\n  lang: "en",\n)', 'Lora'), '#set text(\n  size: 10pt,\n  lang: "en",\n  font: "Lora",\n)');
        assert.equal(setFont('#set text(\n  size: 10pt\n)', 'Lora'), '#set text(\n  size: 10pt,\n  font: "Lora"\n)');
    });

    test('adds a rule when there is none', () => {
        assert.equal(setFont('Body', 'Lora'), '#set text(font: "Lora")\nBody');
    });

    test('ignores brackets and commas inside strings and comments', () => {
        const source = '#set text(font: "A, (B)", // a ) comment\n  size: 10pt)';
        assert.equal(setFont(source, 'Lora'), '#set text(font: "Lora", // a ) comment\n  size: 10pt)');
    });

    test('reads settings with nested values', () => {
        const settings = ruleSettings('#set page(\n  paper: "a4",\n  margin: (x: 2cm, y: 3cm),\n)', 'page');
        assert.deepEqual(settings, { paper: 'a4', margin: '(x: 2cm, y: 3cm)' });
    });
});
