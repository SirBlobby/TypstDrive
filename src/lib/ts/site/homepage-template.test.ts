import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { renderTemplate, TemplateError } from './homepage-template';

const data = {
	site: { name: 'Lab <Docs>', registration_open: false },
	stats: { users: 12, recent_packages: [{ import: '@lab/letter', description: 'Letters' }, { import: '@lab/poster', description: '' }] }
};

describe('homepage template', () => {
	test('fills in values and escapes them', () => {
		assert.equal(renderTemplate('<h1>{{data.site.name}}</h1> {{ data.stats.users }} users', data), '<h1>Lab &lt;Docs&gt;</h1> 12 users');
	});

	test('if, else and unless', () => {
		const template = '{{#if data.site.registration_open}}Sign up{{else}}Ask an admin{{/if}}{{#unless data.site.registration_open}}!{{/unless}}';
		assert.equal(renderTemplate(template, data), 'Ask an admin!');
	});

	test('each loops with this and @index', () => {
		const template = '{{#each data.stats.recent_packages}}{{@index}}:{{this.import}}{{#if description}} ({{description}}){{/if}};{{/each}}';
		assert.equal(renderTemplate(template, data), '0:@lab/letter (Letters);1:@lab/poster;');
	});

	test('missing values render as nothing', () => {
		assert.equal(renderTemplate('[{{data.nothing.here}}]', data), '[]');
	});

	test('broken blocks are reported', () => {
		assert.throws(() => renderTemplate('{{#if data.x}}open', data), TemplateError);
		assert.throws(() => renderTemplate('{{/each}}', data), TemplateError);
		assert.throws(() => renderTemplate('{{#loop data.x}}{{/loop}}', data), TemplateError);
	});
});
