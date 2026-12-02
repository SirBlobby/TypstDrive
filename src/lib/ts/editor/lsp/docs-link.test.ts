import { test } from 'node:test';
import assert from 'node:assert/strict';
import { docsSectionLabel } from './docs-link';

test('names the Typst reference section a docs link points to', () => {
    assert.equal(docsSectionLabel('https://typst.app/docs/reference/model/figure/'), 'Typst reference · Model');
    assert.equal(docsSectionLabel('https://typst.app/docs/reference/text/text/'), 'Typst reference · Text');
    assert.equal(docsSectionLabel('https://typst.app/docs/reference/data-loading/json/#definitions-encode'), 'Typst reference · Data loading');
    assert.equal(docsSectionLabel('https://typst.app/docs/reference/math'), 'Typst reference · Math');
});

test('falls back to a generic label for other links', () => {
    assert.equal(docsSectionLabel('https://typst.app/docs/tutorial/'), 'Documentation');
    assert.equal(docsSectionLabel('https://example.com/x'), 'Documentation');
    assert.equal(docsSectionLabel('not a url'), 'Documentation');
});
