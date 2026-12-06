import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { noteFileOpened, pushRecent, recentFiles } from './recent-files';

describe('recent files', () => {
    test('moves an id to the front without duplicates', () => {
        assert.deepEqual(pushRecent(['a', 'b'], 'b'), ['b', 'a']);
    });

    test('trims to the maximum length', () => {
        assert.deepEqual(pushRecent(['a'], 'c', 2), ['c', 'a']);
        assert.deepEqual(pushRecent(['a', 'b'], 'c', 2), ['c', 'a']);
    });

    test('remembers files per project without session storage', () => {
        noteFileOpened('p1', 'x');
        noteFileOpened('p1', 'y');
        noteFileOpened('p2', 'z');
        assert.deepEqual(recentFiles('p1'), ['y', 'x']);
        assert.deepEqual(recentFiles('p2'), ['z']);
        assert.deepEqual(recentFiles('p3'), []);
    });
});
