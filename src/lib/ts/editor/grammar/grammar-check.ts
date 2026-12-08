import { StateEffect, StateField, type Extension, type Range } from '@codemirror/state';
import { Decoration, EditorView, ViewPlugin, hoverTooltip, type DecorationSet, type ViewUpdate } from '@codemirror/view';
import { checkGrammar, grammarAvailable, type GrammarMatch } from './grammar-api';
import { buildSegments, MAX_CHECKED_CHARACTERS } from './grammar-segments';

const CHECK_DELAY_MS = 1500;

interface MarkedProblem {
    match: GrammarMatch;
    word: string;
}

const ignoredProblems = new Set<string>();
const setProblems = StateEffect.define<Range<Decoration>[]>();
const dropProblem = StateEffect.define<{ from: number; to: number }>();

function ignoreKey(problem: MarkedProblem) {
    return `${problem.match.rule_id}:${problem.word}`;
}

const problemField = StateField.define<DecorationSet>({
    create: () => Decoration.none,
    update(problems, transaction) {
        let next = problems.map(transaction.changes);
        for (const effect of transaction.effects) {
            if (effect.is(setProblems)) next = Decoration.set(effect.value, true);
            if (effect.is(dropProblem)) next = next.update({ filter: (from, to) => from !== effect.value.from || to !== effect.value.to });
        }
        return next;
    },
    provide: (field) => EditorView.decorations.from(field)
});

function checkedWindow(view: EditorView) {
    const doc = view.state.doc;
    if (doc.length <= MAX_CHECKED_CHARACTERS) return { from: 0, to: doc.length };
    const visible = view.visibleRanges[0] ?? { from: 0, to: 0 };
    const middle = Math.floor((visible.from + visible.to) / 2);
    const from = doc.lineAt(Math.max(0, middle - MAX_CHECKED_CHARACTERS / 2)).from;
    const to = doc.lineAt(Math.min(doc.length, from + MAX_CHECKED_CHARACTERS - 1)).from;
    return { from, to };
}

function decorationsFor(view: EditorView, base: number, matches: GrammarMatch[]): Range<Decoration>[] {
    const doc = view.state.doc;
    return matches
        .map((match) => ({ match, from: base + match.offset, to: base + match.offset + match.length }))
        .filter(({ from, to }) => to > from && to <= doc.length)
        .map(({ match, from, to }) => ({ match, from, to, word: doc.sliceString(from, to) }))
        .filter((problem) => !ignoredProblems.has(ignoreKey(problem)))
        .map(({ match, from, to, word }) =>
            Decoration.mark({ class: 'cm-grammar-problem', problem: { match, word } satisfies MarkedProblem }).range(from, to)
        );
}

function checkerPlugin(language: string) {
    return ViewPlugin.fromClass(
        class {
            timer: ReturnType<typeof setTimeout> | undefined;
            request: AbortController | null = null;

            constructor(readonly view: EditorView) {
                this.schedule();
            }

            update(update: ViewUpdate) {
                if (update.docChanged || update.viewportChanged) this.schedule();
            }

            schedule() {
                clearTimeout(this.timer);
                this.timer = setTimeout(() => this.run(), CHECK_DELAY_MS);
            }

            async run() {
                if (!(await grammarAvailable())) return;
                this.request?.abort();
                const request = new AbortController();
                this.request = request;
                const { from, to } = checkedWindow(this.view);
                const checkedText = this.view.state.doc.sliceString(from, to);
                if (!checkedText.trim()) return;
                try {
                    const matches = await checkGrammar(buildSegments(checkedText), language, request.signal);
                    if (request.signal.aborted || this.view.state.doc.sliceString(from, to) !== checkedText) return;
                    this.view.dispatch({ effects: setProblems.of(decorationsFor(this.view, from, matches)) });
                } catch {}
            }

            destroy() {
                clearTimeout(this.timer);
                this.request?.abort();
            }
        }
    );
}

function problemAt(view: EditorView, position: number) {
    let found: { from: number; to: number; problem: MarkedProblem } | null = null;
    view.state.field(problemField).between(position, position, (from, to, decoration) => {
        found = { from, to, problem: decoration.spec.problem as MarkedProblem };
        return false;
    });
    return found as { from: number; to: number; problem: MarkedProblem } | null;
}

function tooltipButton(label: string, className: string, onClick: () => void) {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = className;
    button.textContent = label;
    button.addEventListener('mousedown', (event) => event.preventDefault());
    button.addEventListener('click', onClick);
    return button;
}

const problemTooltip = hoverTooltip((view, position) => {
    const found = problemAt(view, position);
    if (!found) return null;
    const { from, to, problem } = found;
    return {
        pos: from,
        end: to,
        above: true,
        create() {
            const dom = document.createElement('div');
            dom.className = 'cm-grammar-tooltip';
            const message = document.createElement('p');
            message.textContent = problem.match.message;
            dom.append(message);
            const actions = document.createElement('div');
            actions.className = 'cm-grammar-actions';
            for (const replacement of problem.match.replacements) {
                actions.append(
                    tooltipButton(replacement || '(remove)', 'cm-grammar-fix', () => {
                        view.dispatch({ changes: { from, to, insert: replacement }, effects: dropProblem.of({ from, to }) });
                        view.focus();
                    })
                );
            }
            actions.append(
                tooltipButton('Ignore', 'cm-grammar-ignore', () => {
                    ignoredProblems.add(ignoreKey(problem));
                    view.dispatch({ effects: dropProblem.of({ from, to }) });
                })
            );
            dom.append(actions);
            return { dom };
        }
    };
});

const grammarTheme = EditorView.baseTheme({
    '.cm-grammar-problem': { textDecoration: 'underline wavy #3b82f6', textDecorationSkipInk: 'none', textUnderlineOffset: '3px' },
    '.cm-grammar-tooltip': { maxWidth: '22rem', padding: '0.5rem 0.65rem', fontSize: '0.8rem' },
    '.cm-grammar-tooltip p': { margin: '0 0 0.4rem' },
    '.cm-grammar-actions': { display: 'flex', flexWrap: 'wrap', gap: '0.3rem' },
    '.cm-grammar-fix': { padding: '0.1rem 0.45rem', borderRadius: '0.25rem', background: 'var(--color-accent)', color: 'white', fontWeight: '600' },
    '.cm-grammar-ignore': { padding: '0.1rem 0.45rem', borderRadius: '0.25rem', opacity: '0.75' }
});

export function grammarCheckExtension(enabled: boolean, language: string): Extension {
    if (!enabled) return [];
    return [problemField, checkerPlugin(language), problemTooltip, grammarTheme];
}
