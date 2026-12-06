import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { changedSince, merge, type SceneElement } from './elements';

function element(id: string, version: number, index: string, versionNonce = 1): SceneElement {
	return { id, version, versionNonce, index };
}

describe('drawing elements', () => {
	test('only elements with a higher version count as changed', () => {
		const known = new Map([['a', 2], ['b', 1]]);
		const changed = changedSince([element('a', 2, 'a0'), element('b', 3, 'a1'), element('c', 1, 'a2')], known);
		assert.deepEqual(changed.map((item) => item.id), ['b', 'c']);
	});

	test('the newer version of an element wins and order follows the index', () => {
		const local = [element('a', 3, 'a1'), element('b', 1, 'a0')];
		const remote = [element('a', 2, 'a9'), element('b', 2, 'a2'), element('c', 1, 'a1V')];
		const merged = merge(local, remote);
		assert.deepEqual(merged.map((item) => [item.id, item.version]), [['a', 3], ['c', 1], ['b', 2]]);
	});

	test('equal versions are settled the same way on every computer', () => {
		const first = merge([element('a', 2, 'a0', 5)], [element('a', 2, 'a0', 3)]);
		const second = merge([element('a', 2, 'a0', 3)], [element('a', 2, 'a0', 5)]);
		assert.equal(first[0].versionNonce, 3);
		assert.equal(second[0].versionNonce, 3);
	});
});
