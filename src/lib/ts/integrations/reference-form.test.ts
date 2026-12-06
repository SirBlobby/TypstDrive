import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { cslFromForm, formFromCsl } from './reference-form';

describe('reference form', () => {
	test('round-trips people, dates and fields', () => {
		const csl = {
			type: 'article-journal',
			title: 'Deep learning',
			author: [{ family: 'LeCun', given: 'Yann' }, { literal: 'Google Brain Team' }],
			issued: { 'date-parts': [[2015, 5]] },
			'container-title': 'Nature',
			DOI: '10.1038/nature14539'
		};
		const form = formFromCsl(csl, 'lecun2015');
		assert.equal(form.authors, 'LeCun, Yann\n{Google Brain Team}');
		assert.equal(form.year, '2015');
		assert.equal(form.month, '5');
		const back = cslFromForm(form, csl);
		assert.deepEqual(back.author, csl.author);
		assert.deepEqual(back.issued, csl.issued);
		assert.equal(back['citation-key'], 'lecun2015');
	});

	test('reads names written first-name first and drops empty fields', () => {
		const form = formFromCsl({ type: 'book', title: 'A Book', volume: '2' });
		const csl = cslFromForm({ ...form, authors: 'Ada Lovelace', fields: { ...form.fields, volume: '' } });
		assert.deepEqual(csl.author, [{ family: 'Lovelace', given: 'Ada' }]);
		assert.equal(csl.volume, undefined);
		assert.equal(csl.issued, undefined);
	});
});
