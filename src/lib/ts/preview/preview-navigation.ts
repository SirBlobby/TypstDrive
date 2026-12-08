import type { FitMode } from './preview-controls';

const PAGE_TOP_GAP = 16;

function pageElements(viewport: HTMLElement): HTMLElement[] {
    return [...viewport.querySelectorAll<HTMLElement>('[data-page]')];
}

function contentSize(viewport: HTMLElement): { width: number; height: number } {
    const style = getComputedStyle(viewport);
    return {
        width: viewport.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight),
        height: viewport.clientHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom)
    };
}

export function fittingZoom(viewport: HTMLElement, mode: FitMode): number | null {
    const firstPage = pageElements(viewport)[0];
    if (!firstPage || firstPage.offsetWidth === 0 || firstPage.offsetHeight === 0) return null;
    const available = contentSize(viewport);
    const widthRatio = available.width / firstPage.offsetWidth;
    const heightRatio = available.height / firstPage.offsetHeight;
    const ratio = mode === 'fit-page' ? Math.min(widthRatio, heightRatio) : widthRatio;
    return Math.floor(ratio * 100);
}

export function currentPage(viewport: HTMLElement): number {
    const readingLine = viewport.getBoundingClientRect().top + viewport.clientHeight / 3;
    let current = 0;
    for (const page of pageElements(viewport)) {
        if (current > 0 && page.getBoundingClientRect().top > readingLine) break;
        current = Number(page.dataset.page);
    }
    return current;
}

export function scrollToPage(viewport: HTMLElement, pageNumber: number) {
    const page = viewport.querySelector<HTMLElement>(`[data-page="${pageNumber}"]`);
    if (!page) return;
    const offset = page.getBoundingClientRect().top - viewport.getBoundingClientRect().top;
    viewport.scrollTo({ top: viewport.scrollTop + offset - PAGE_TOP_GAP, behavior: 'smooth' });
}
