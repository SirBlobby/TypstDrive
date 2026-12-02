import { tooltips, type EditorView } from '@codemirror/view';

function spaceBetweenToolbarAndFooter(view: EditorView) {
    const page = view.dom.ownerDocument.documentElement;
    const workArea = view.dom.closest('main')?.getBoundingClientRect();
    return {
        top: Math.max(0, workArea?.top ?? 0),
        bottom: Math.min(page.clientHeight, workArea?.bottom ?? page.clientHeight),
        left: 0,
        right: page.clientWidth
    };
}

export const tooltipsInWorkArea = tooltips({ tooltipSpace: spaceBetweenToolbarAndFooter });
