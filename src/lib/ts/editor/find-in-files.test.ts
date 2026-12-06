import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { buildMatcher, findMatches, MAX_MATCHES, replacementAt, searchFiles, type FindOptions } from './find-in-files';

const opts = (query: string, o: Partial<FindOptions> = {}): FindOptions => ({ query, matchCase: false, wholeWord: false, regex: false, ...o });
const text = 'Attention here.\nself-attention and attentional\r\nnone';

describe('find in files', () => {
    test('case-insensitive by default, case-sensitive on request', () => {
        const m = buildMatcher(opts('attention'));
        assert.ok(m?.ok);
        assert.equal(findMatches(text, m.regex).matches.length, 3);
        const c = buildMatcher(opts('attention', { matchCase: true }));
        assert.ok(c?.ok);
        assert.equal(findMatches(text, c.regex).matches.length, 2);
    });

    test('whole words skip attentional and keep self-attention', () => {
        const m = buildMatcher(opts('attention', { wholeWord: true }));
        assert.ok(m?.ok);
        assert.deepEqual(findMatches(text, m.regex).matches.map((x) => [x.line, x.column]), [[1, 0], [2, 5]]);
    });

    test('reports offsets, line text without carriage return and columns', () => {
        const m = buildMatcher(opts('attentional'));
        assert.ok(m?.ok);
        const [match] = findMatches(text, m.regex).matches;
        assert.equal(match.lineText, 'self-attention and attentional');
        assert.equal(match.line, 2);
        assert.equal(match.column, 19);
        assert.equal(text.slice(match.from, match.to), 'attentional');
        const n = buildMatcher(opts('none'));
        assert.ok(n?.ok);
        assert.deepEqual(findMatches(text, n.regex).matches.map((x) => [x.line, x.column, x.lineText]), [[3, 0, 'none']]);
    });

    test('short plain queries are ignored, invalid regex reports an error', () => {
        assert.equal(buildMatcher(opts('')), null);
        assert.equal(buildMatcher(opts('a')), null);
        assert.ok(buildMatcher(opts('a', { regex: true }))?.ok);
        const bad = buildMatcher(opts('(', { regex: true }));
        assert.equal(bad?.ok, false);
        assert.ok(bad && !bad.ok && bad.error.length > 0);
        const wrapped = buildMatcher(opts('(', { regex: true, wholeWord: true }));
        assert.ok(wrapped && !wrapped.ok);
        assert.ok(!wrapped.error.includes('\\p{L}'), wrapped.error);
        assert.ok(!wrapped.error.startsWith('Invalid regular expression'), wrapped.error);
    });

    test('plain queries treat regex characters literally', () => {
        const m = buildMatcher(opts('a.b'));
        assert.ok(m?.ok);
        assert.deepEqual(findMatches('axb a.b', m.regex).matches.map((x) => x.from), [4]);
    });

    test('regex that matches empty strings does not hang or return empty matches', () => {
        const m = buildMatcher(opts('x*', { regex: true }));
        assert.ok(m?.ok);
        assert.deepEqual(findMatches('axxb', m.regex).matches.map((x) => x.text), ['xx']);
        for (const query of ['^', '\\b', '$']) {
            const e = buildMatcher(opts(query, { regex: true }));
            assert.ok(e?.ok);
            assert.deepEqual(findMatches('ab cd\nef', e.regex).matches, []);
        }
    });

    test('results stop at the limit', () => {
        const m = buildMatcher(opts('ab'));
        assert.ok(m?.ok);
        const r = findMatches('ab '.repeat(1500), m.regex);
        assert.equal(r.matches.length, MAX_MATCHES);
        assert.equal(r.truncated, true);
        assert.equal(findMatches('ab ab', m.regex).truncated, false);
    });

    test('replacement expands groups only in regex mode', () => {
        const re = buildMatcher(opts('(\\w+)-attention', { regex: true }));
        assert.ok(re?.ok);
        assert.deepEqual(replacementAt('a self-attention b', re.regex, 2, '$1 attention', true), { matched: 'self-attention', replacement: 'self attention' });
        const plain = buildMatcher(opts('attention'));
        assert.ok(plain?.ok);
        assert.deepEqual(replacementAt('attention', plain.regex, 0, '$& $1', false), { matched: 'attention', replacement: '$& $1' });
    });

    test('replacement sees the text around the match', () => {
        const cases: [string, string, number, string, string][] = [
            ['foo(?=bar)', 'foobar', 0, 'X', 'X'],
            ['(?<=\\$)\\w+', 'cost $price', 6, 'N', 'N'],
            ['\\Bing', 'testing', 4, 'ed', 'ed'],
            ['b', 'ab', 1, '[$`]', '[a]']
        ];
        for (const [query, text, from, replace, expected] of cases) {
            const m = buildMatcher(opts(query, { regex: true }));
            assert.ok(m?.ok, query);
            assert.equal(replacementAt(text, m.regex, from, replace, true)?.replacement, expected, query);
        }
    });

    test('no replacement where the query does not match any more', () => {
        const m = buildMatcher(opts('cat', { wholeWord: true }));
        assert.ok(m?.ok);
        assert.equal(replacementAt('a cats', m.regex, 2, 'dog', false), null);
        assert.equal(replacementAt('a cat', m.regex, 1, 'dog', false), null);
    });

    test('anchors match at every line and Typst escapes are accepted', () => {
        const heading = buildMatcher(opts('^= ', { regex: true }));
        assert.ok(heading?.ok);
        assert.deepEqual(findMatches('= One\ntext\n= Two', heading.regex).matches.map((x) => x.line), [1, 3]);
        const hash = buildMatcher(opts('\\#\\w+', { regex: true }));
        assert.ok(hash?.ok);
        assert.deepEqual(findMatches('#set and #show', hash.regex).matches.map((x) => x.text), ['#set', '#show']);
    });

    test('searches files in path order and caps the total', () => {
        const m = buildMatcher(opts('ab'));
        assert.ok(m?.ok);
        const docs = [
            { id: 'z', path: 'z.typ', text: 'ab ab' },
            { id: 'a', path: 'a/a.typ', text: 'none' },
            { id: 'm', path: 'm.typ', text: 'ab' }
        ];
        const all = searchFiles(docs, m.regex);
        assert.deepEqual(all.results.map((r) => [r.fileId, r.match.from]), [['m', 0], ['z', 0], ['z', 3]]);
        assert.equal(all.fileCount, 2);
        assert.equal(all.truncated, false);
        const capped = searchFiles(docs, m.regex, 2);
        assert.deepEqual(capped.results.map((r) => r.fileId), ['m', 'z']);
        assert.equal(capped.truncated, true);
        assert.equal(capped.results[1].text, 'ab ab');
    });
});
