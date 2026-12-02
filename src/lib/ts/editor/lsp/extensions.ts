import {
	serverCompletion,
	signatureHelp,
	hoverTooltips,
	renameKeymap,
	jumpToDefinitionKeymap,
	findReferencesKeymap
} from '@codemirror/lsp-client';
import { keymap, ViewPlugin, EditorView } from '@codemirror/view';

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

	const docsButton = document.createElement('a');
	docsButton.href = safeHref;
	docsButton.target = '_blank';
	docsButton.rel = 'noopener noreferrer';
	docsButton.title = 'Open documentation';
	docsButton.setAttribute('aria-label', 'Open documentation');
	docsButton.className = 'cm-lsp-docs-btn';

	const icon = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
	icon.setAttribute('viewBox', '0 0 24 24');
	icon.setAttribute('width', '16');
	icon.setAttribute('height', '16');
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
	docsButton.appendChild(icon);
	tooltip.appendChild(docsButton);
	tooltip.classList.add('cm-lsp-has-docs');
	docsParent?.remove();
}

const hoverTooltipPostProcess = ViewPlugin.fromClass(
	class {
		private observer: MutationObserver;
		constructor(_view: EditorView) {
			this.observer = new MutationObserver((mutations) => {
				for (const mutation of mutations) {
					for (const node of mutation.addedNodes) {
						if (!(node instanceof HTMLElement)) continue;
						const tooltip = node.classList.contains('cm-lsp-hover-tooltip')
							? node
							: node.querySelector<HTMLElement>('.cm-lsp-hover-tooltip');
						if (tooltip) processHoverTooltip(tooltip);
					}
				}
			});
			this.observer.observe(document.body, { childList: true, subtree: true });
		}
		destroy() {
			this.observer.disconnect();
		}
	}
);

const hoverTooltipTheme = EditorView.baseTheme({
	'.cm-tooltip.cm-tooltip-hover.cm-lsp-hover-host': {
		display: 'flex',
		flexDirection: 'column',
		maxWidth: '480px',
		maxHeight: '320px',
		overflow: 'hidden',
		backgroundColor: 'var(--editor-tooltip-surface, var(--color-surface))',
		border: '1px solid var(--editor-tooltip-border, var(--color-line))',
		borderRadius: '8px',
		boxShadow: '0 10px 28px rgb(0 0 0 / 0.22), 0 2px 6px rgb(0 0 0 / 0.12)',
	},
	'.cm-tooltip.cm-tooltip-hover .cm-lsp-hover-tooltip': {
		position: 'relative',
		display: 'flex',
		flexDirection: 'column',
		flex: '1 1 auto',
		minHeight: '0',
		maxWidth: '480px',
		maxHeight: '320px',
		padding: '0',
		overflow: 'hidden',
		fontSize: '13px',
		lineHeight: '1.5',
	},
	'.cm-lsp-hover-content': {
		minWidth: '0',
		minHeight: '0',
		padding: '4px 7px',
		overflow: 'auto',
		overscrollBehavior: 'contain',
	},
	'.cm-lsp-hover-tooltip.cm-lsp-has-docs .cm-lsp-hover-content > :first-child': {
		marginRight: '44px',
	},
	'.cm-lsp-hover-tooltip .cm-lsp-docs-btn': {
		position: 'absolute',
		top: '6px',
		right: '20px',
		zIndex: '1',
		display: 'inline-flex',
		alignItems: 'center',
		justifyContent: 'center',
		boxSizing: 'border-box',
		width: '26px',
		height: '26px',
		color: 'var(--color-accent)',
		backgroundColor: 'color-mix(in srgb, var(--color-accent) 12%, var(--editor-tooltip-surface, var(--color-surface)))',
		border: '1px solid color-mix(in srgb, var(--color-accent) 40%, transparent)',
		borderRadius: '4px',
		textDecoration: 'none',
		boxShadow: '0 1px 4px rgb(0 0 0 / 0.18)',
		cursor: 'pointer',
	},
	'.cm-lsp-hover-tooltip .cm-lsp-docs-btn:hover': {
		backgroundColor: 'color-mix(in srgb, var(--color-accent) 22%, var(--editor-tooltip-surface, var(--color-surface)))',
	},
	'.cm-lsp-hover-tooltip .cm-lsp-docs-btn:focus-visible': {
		outline: '2px solid var(--color-accent)',
		outlineOffset: '2px',
	},
	'.cm-lsp-hover-tooltip p': {
		margin: '4px 0',
	},
	'.cm-lsp-hover-tooltip pre': {
		margin: '6px 0',
		padding: '8px 10px',
		backgroundColor: 'var(--color-surface-muted)',
		border: '1px solid var(--color-line)',
		borderRadius: '6px',
		overflowX: 'auto',
		fontSize: '12px',
	},
	'.cm-lsp-hover-tooltip code': {
		fontFamily: 'monospace',
		fontSize: '12px',
		backgroundColor: 'var(--color-surface-muted)',
		padding: '1px 4px',
		borderRadius: '3px',
	},
	'.cm-lsp-hover-tooltip pre code': {
		backgroundColor: 'transparent',
		padding: '0',
	},
	'.cm-lsp-hover-tooltip a': {
		color: 'var(--color-accent)',
		textDecoration: 'underline',
	},
	'.cm-lsp-hover-tooltip hr': {
		border: 'none',
		borderTop: '1px solid var(--color-line)',
		margin: '6px 0',
	},
	'.cm-lsp-hover-tooltip h1, .cm-lsp-hover-tooltip h2, .cm-lsp-hover-tooltip h3': {
		margin: '6px 0 2px',
		fontWeight: '600',
	},
});

export function typstLspExtensions() {
	return [
		serverCompletion(),
		signatureHelp(),
		hoverTooltips(),
		hoverTooltipPostProcess,
		hoverTooltipTheme,
		keymap.of([...renameKeymap, ...jumpToDefinitionKeymap, ...findReferencesKeymap])
	];
}
