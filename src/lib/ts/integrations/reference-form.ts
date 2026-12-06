import type { Csl } from './references';

export const REFERENCE_TYPES: { value: string; label: string }[] = [
	{ value: 'article-journal', label: 'Journal article' },
	{ value: 'paper-conference', label: 'Conference paper' },
	{ value: 'book', label: 'Book' },
	{ value: 'chapter', label: 'Book chapter' },
	{ value: 'thesis', label: 'Thesis' },
	{ value: 'report', label: 'Report' },
	{ value: 'webpage', label: 'Web page' },
	{ value: 'article', label: 'Preprint or article' },
	{ value: 'manuscript', label: 'Manuscript' },
	{ value: 'document', label: 'Other' }
];

const TEXT_FIELDS = [
	'title',
	'container-title',
	'volume',
	'issue',
	'page',
	'publisher',
	'publisher-place',
	'edition',
	'DOI',
	'URL',
	'ISBN',
	'ISSN',
	'abstract',
	'note'
] as const;

export type TextField = (typeof TEXT_FIELDS)[number];

export interface ReferenceForm {
	type: string;
	citationKey: string;
	authors: string;
	editors: string;
	year: string;
	month: string;
	day: string;
	fields: Record<TextField, string>;
}

type Person = { family?: string; given?: string; literal?: string };

function peopleToLines(value: unknown) {
	if (!Array.isArray(value)) return '';
	return (value as Person[])
		.map((person) => (person.literal ? `{${person.literal}}` : person.given ? `${person.family ?? ''}, ${person.given}` : (person.family ?? '')))
		.filter(Boolean)
		.join('\n');
}

function linesToPeople(lines: string): Person[] {
	return lines
		.split('\n')
		.map((line) => line.trim())
		.filter(Boolean)
		.map((line) => {
			if (line.startsWith('{') && line.endsWith('}')) return { literal: line.slice(1, -1).trim() };
			const [family, ...given] = line.split(',');
			if (given.length) return { family: family.trim(), given: given.join(',').trim() };
			const words = line.split(/\s+/);
			if (words.length === 1) return { family: words[0] };
			return { family: words[words.length - 1], given: words.slice(0, -1).join(' ') };
		});
}

export function formFromCsl(csl: Csl, citationKey = ''): ReferenceForm {
	const parts = (csl.issued as { 'date-parts'?: number[][] } | undefined)?.['date-parts']?.[0] ?? [];
	const fields = Object.fromEntries(TEXT_FIELDS.map((field) => [field, csl[field] === undefined ? '' : String(csl[field])])) as Record<TextField, string>;
	return {
		type: typeof csl.type === 'string' ? csl.type : 'article-journal',
		citationKey,
		authors: peopleToLines(csl.author),
		editors: peopleToLines(csl.editor),
		year: parts[0] === undefined ? '' : String(parts[0]),
		month: parts[1] === undefined ? '' : String(parts[1]),
		day: parts[2] === undefined ? '' : String(parts[2]),
		fields
	};
}

export function cslFromForm(form: ReferenceForm, original: Csl = {}): Csl {
	const csl: Csl = { ...original, type: form.type };
	for (const field of TEXT_FIELDS) {
		const value = form.fields[field].trim();
		if (value) csl[field] = value;
		else delete csl[field];
	}
	const authors = linesToPeople(form.authors);
	const editors = linesToPeople(form.editors);
	if (authors.length) csl.author = authors;
	else delete csl.author;
	if (editors.length) csl.editor = editors;
	else delete csl.editor;
	const date = [form.year, form.month, form.day].map((part) => Number.parseInt(part, 10));
	const dateParts = [];
	for (const part of date) {
		if (Number.isNaN(part)) break;
		dateParts.push(part);
	}
	if (dateParts.length) csl.issued = { 'date-parts': [dateParts] };
	else delete csl.issued;
	const key = form.citationKey.trim();
	if (key) csl['citation-key'] = key;
	else delete csl['citation-key'];
	return csl;
}

export function emptyForm(): ReferenceForm {
	return formFromCsl({ type: 'article-journal' });
}
