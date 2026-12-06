import {
	serverCompletion,
	signatureHelp,
	hoverTooltips,
	renameKeymap,
	jumpToDefinitionKeymap,
	findReferencesKeymap
} from '@codemirror/lsp-client';
import { keymap, ViewPlugin, EditorView } from '@codemirror/view';
import { highlightCodeBlocks } from './code-highlight';
import { hoverTooltipTheme } from './hover-theme';
import { docsSectionLabel } from './docs-link';

function removeTrailingDivider(content: HTMLElement) {
	const lastElement = content.lastElementChild;
	if (lastElement?.tagName === 'HR') lastElement.remove();
}

function elementsWithClass(root: HTMLElement, className: string): HTMLElement[] {
	const descendants = [...root.querySelectorAll<HTMLElement>(`.${className}`)];
	return root.classList.contains(className) ? [root, ...descendants] : descendants;
}

function processHoverTooltip(tooltip: HTMLElement) {
	if (tooltip.querySelector('.cm-lsp-hover-content')) return;

	tooltip.querySelectorAll<HTMLAnchorElement>('a[href]').forEach((anchor) => {
		try {
			const url = new URL(anchor.href, location.href);
			if (url.protocol !== 'https:' && url.protocol !== 'http:') { anchor.removeAttribute('href'); return; }
		} catch { anchor.removeAttribute('href'); return; }
		anchor.target = '_blank';
		anchor.rel = 'noopener noreferrer';
	});

	const paragraphs = tooltip.querySelectorAll('p');
	let docsAnchor: HTMLAnchorElement | null = null;
	let docsParent: HTMLElement | null = null;
	for (let i = paragraphs.length - 1; i >= 0; i--) {
		const paragraph = paragraphs[i] as HTMLElement;
		const links = paragraph.querySelectorAll('a[href]');
		if (links.length === 1 && paragraph.textContent?.trim() === (links[0] as HTMLAnchorElement).textContent?.trim()) {
			docsAnchor = links[0] as HTMLAnchorElement;
			docsParent = paragraph;
			break;
		}
	}
	const content = document.createElement('div');
	content.className = 'cm-lsp-hover-content';
	while (tooltip.firstChild) content.appendChild(tooltip.firstChild);
	tooltip.appendChild(content);
	tooltip.closest('.cm-tooltip-hover')?.classList.add('cm-lsp-hover-host');

	if (!docsAnchor) return;

	let safeHref: string;
	try {
		const url = new URL(docsAnchor.href, location.href);
		if (url.protocol !== 'https:' && url.protocol !== 'http:') return;
		safeHref = url.href;
	} catch {
		return;
	}

	const docsLink = document.createElement('a');
	docsLink.href = safeHref;
	docsLink.target = '_blank';
	docsLink.rel = 'noopener noreferrer';
	docsLink.className = 'cm-lsp-docs-link';

	const icon = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
	icon.setAttribute('viewBox', '0 0 24 24');
	icon.setAttribute('width', '14');
	icon.setAttribute('height', '14');
	icon.setAttribute('fill', 'none');
	icon.setAttribute('stroke', 'currentColor');
	icon.setAttribute('stroke-width', '2');
	icon.setAttribute('stroke-linecap', 'round');
	icon.setAttribute('stroke-linejoin', 'round');
	icon.setAttribute('aria-hidden', 'true');
	icon.setAttribute('focusable', 'false');
	const path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
	path.setAttribute('d', 'M15 3h6v6M10 14 21 3M21 14v5a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5');
	icon.appendChild(path);
	const section = document.createElement('span');
	section.className = 'cm-lsp-docs-section';
	section.textContent = docsSectionLabel(safeHref);
	docsLink.append(icon, 'Open documentation', section);
	tooltip.appendChild(docsLink);
	docsParent?.remove();
	removeTrailingDivider(content);
}

const tooltipPostProcess = ViewPlugin.fromClass(
	class {
		private observer: MutationObserver;
		constructor(view: EditorView) {
			this.observer = new MutationObserver((mutations) => {
				for (const mutation of mutations) {
					for (const node of mutation.addedNodes) {
						if (!(node instanceof HTMLElement)) continue;
						for (const documentation of elementsWithClass(node, 'cm-lsp-documentation')) highlightCodeBlocks(documentation, view);
						for (const tooltip of elementsWithClass(node, 'cm-lsp-hover-tooltip')) processHoverTooltip(tooltip);
					}
				}
			});
			this.observer.observe(view.dom, { childList: true, subtree: true });
		}
		destroy() {
			this.observer.disconnect();
		}
	}
);

export function typstLspExtensions() {
	return [
		serverCompletion(),
		signatureHelp(),
		hoverTooltips(),
		tooltipPostProcess,
		hoverTooltipTheme,
		keymap.of([...renameKeymap, ...jumpToDefinitionKeymap, ...findReferencesKeymap])
	];
}
