import type { EditorState } from '@codemirror/state';
import type { EditorView } from '@codemirror/view';
import { wrapSelection } from '../insert';

export type QuickAddLanguage = 'typst' | 'latex';

type Template = [prefix: string, placeholder: string, suffix: string];

export interface MathTemplate {
    id: string;
    label: string;
    preview: string;
    keywords: string[];
    typst: Template;
    latex: Template;
}

const LOOK_BEHIND = 20000;
const LATEX_MATH_ENVIRONMENTS = /\\(begin|end)\{(equation|align|gather|multline|eqnarray|math|displaymath)\*?\}/g;

export const mathTemplates: MathTemplate[] = [
    { id: 'fraction', label: 'Fraction', preview: 'a/b', keywords: ['frac', 'divide'], typst: ['frac(', 'a', ', b)'], latex: ['\\frac{', 'a', '}{b}'] },
    { id: 'sqrt', label: 'Square root', preview: '√x', keywords: ['sqrt', 'radical'], typst: ['sqrt(', 'x', ')'], latex: ['\\sqrt{', 'x', '}'] },
    { id: 'root', label: 'Nth root', preview: 'ⁿ√x', keywords: ['root', 'radical'], typst: ['root(n, ', 'x', ')'], latex: ['\\sqrt[n]{', 'x', '}'] },
    { id: 'power', label: 'Power', preview: 'x²', keywords: ['exponent', 'superscript', 'squared'], typst: ['', 'x', '^2'], latex: ['', 'x', '^{2}'] },
    { id: 'subscript', label: 'Subscript', preview: 'xᵢ', keywords: ['index'], typst: ['', 'x', '_i'], latex: ['', 'x', '_{i}'] },
    { id: 'sum', label: 'Sum', preview: '∑', keywords: ['sigma', 'series'], typst: ['sum_(i=1)^n ', 'a_i', ''], latex: ['\\sum_{i=1}^{n} ', 'a_i', ''] },
    { id: 'product', label: 'Product', preview: '∏', keywords: ['prod', 'pi'], typst: ['product_(i=1)^n ', 'a_i', ''], latex: ['\\prod_{i=1}^{n} ', 'a_i', ''] },
    { id: 'integral', label: 'Integral', preview: '∫', keywords: ['int', 'integrate'], typst: ['integral_a^b ', 'f(x)', ' dif x'], latex: ['\\int_{a}^{b} ', 'f(x)', ' \\, dx'] },
    { id: 'limit', label: 'Limit', preview: 'lim', keywords: ['lim', 'approaches'], typst: ['lim_(x -> 0) ', 'f(x)', ''], latex: ['\\lim_{x \\to 0} ', 'f(x)', ''] },
    { id: 'derivative', label: 'Derivative', preview: 'dy/dx', keywords: ['differential', 'dif'], typst: ['(dif ', 'y', ')/(dif x)'], latex: ['\\frac{d', 'y', '}{dx}'] },
    { id: 'partial', label: 'Partial derivative', preview: '∂f/∂x', keywords: ['partial'], typst: ['(partial ', 'f', ')/(partial x)'], latex: ['\\frac{\\partial ', 'f', '}{\\partial x}'] },
    { id: 'binomial', label: 'Binomial', preview: '(n k)', keywords: ['binom', 'choose'], typst: ['binom(', 'n', ', k)'], latex: ['\\binom{', 'n', '}{k}'] },
    { id: 'abs', label: 'Absolute value', preview: '|x|', keywords: ['abs', 'modulus'], typst: ['abs(', 'x', ')'], latex: ['\\left| ', 'x', ' \\right|'] },
    { id: 'norm', label: 'Norm', preview: '‖x‖', keywords: ['length'], typst: ['norm(', 'x', ')'], latex: ['\\left\\| ', 'x', ' \\right\\|'] },
    { id: 'floor', label: 'Floor', preview: '⌊x⌋', keywords: ['round down'], typst: ['floor(', 'x', ')'], latex: ['\\lfloor ', 'x', ' \\rfloor'] },
    { id: 'ceil', label: 'Ceiling', preview: '⌈x⌉', keywords: ['ceil', 'round up'], typst: ['ceil(', 'x', ')'], latex: ['\\lceil ', 'x', ' \\rceil'] },
    { id: 'hat', label: 'Hat', preview: 'x̂', keywords: ['accent', 'estimate'], typst: ['hat(', 'x', ')'], latex: ['\\hat{', 'x', '}'] },
    { id: 'arrow', label: 'Vector arrow', preview: 'v⃗', keywords: ['vec', 'accent'], typst: ['arrow(', 'v', ')'], latex: ['\\vec{', 'v', '}'] },
    { id: 'overline', label: 'Overline', preview: 'x̄', keywords: ['bar', 'mean', 'accent'], typst: ['overline(', 'x', ')'], latex: ['\\overline{', 'x', '}'] },
    { id: 'set', label: 'Set', preview: '{x | …}', keywords: ['braces', 'such that'], typst: ['{ ', 'x', ' | x > 0 }'], latex: ['\\{ ', 'x', ' \\mid x > 0 \\}'] },
    { id: 'text', label: 'Text in math', preview: '"abc"', keywords: ['words', 'label'], typst: ['"', 'text', '"'], latex: ['\\text{', 'text', '}'] }
];

function unescapedCount(text: string, character: string) {
    let count = 0;
    for (let index = 0; index < text.length; index++) {
        if (text[index] === '\\') index++;
        else if (text[index] === character) count++;
    }
    return count;
}

function insideLatexEnvironment(before: string) {
    let depth = 0;
    for (const match of before.matchAll(LATEX_MATH_ENVIRONMENTS)) depth += match[1] === 'begin' ? 1 : -1;
    if (depth > 0) return true;
    return before.lastIndexOf('\\[') > before.lastIndexOf('\\]');
}

export function isInsideMath(state: EditorState, language: QuickAddLanguage) {
    const position = state.selection.main.from;
    const before = state.doc.sliceString(Math.max(0, position - LOOK_BEHIND), position);
    if (unescapedCount(before, '$') % 2 === 1) return true;
    return language === 'latex' && insideLatexEnvironment(before);
}

export function insertMathTemplate(view: EditorView, template: MathTemplate, language: QuickAddLanguage) {
    const [prefix, placeholder, suffix] = template[language];
    if (isInsideMath(view.state, language)) {
        wrapSelection(view, prefix, suffix, placeholder);
    } else {
        wrapSelection(view, `$${prefix}`, `${suffix}$`, placeholder);
    }
}
