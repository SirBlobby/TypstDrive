import {
	serverCompletion,
	signatureHelp,
	hoverTooltips,
	renameKeymap,
	jumpToDefinitionKeymap,
	findReferencesKeymap
} from '@codemirror/lsp-client';
import { keymap, ViewPlugin, EditorView } from '@codemirror/view';

function processHoverTooltip(el: HTMLElement) {
	// Set safe links to open in a new tab; drop any non-http(s) anchors
	el.querySelectorAll<HTMLAnchorElement>('a[href]').forEach((a) => {
		try {
			const u = new URL(a.href, location.href);
			if (u.protocol !== 'https:' && u.protocol !== 'http:') { a.removeAttribute('href'); return; }
		} catch { a.removeAttribute('href'); return; }
		a.target = '_blank';
		a.rel = 'noopener noreferrer';
	});

	// Find the last standalone link (the "Open docs" link tinymist puts at the end)
	const paragraphs = el.querySelectorAll('p');
	let docsAnchor: HTMLAnchorElement | null = null;
	let docsParent: HTMLElement | null = null;
	for (let i = paragraphs.length - 1; i >= 0; i--) {
		const p = paragraphs[i] as HTMLElement;
		const links = p.querySelectorAll('a[href]');
		if (links.length === 1 && p.textContent?.trim() === (links[0] as HTMLAnchorElement).textContent?.trim()) {
			docsAnchor = links[0] as HTMLAnchorElement;
			docsParent = p;
			break;
		}
	}
	if (!docsAnchor) return;

	// Validate URL scheme before creating the button — drop javascript: and other non-web schemes
	let safeHref: string;
	try {
		const u = new URL(docsAnchor.href, location.href);
		if (u.protocol !== 'https:' && u.protocol !== 'http:') return;
		safeHref = u.href;
	} catch {
		return;
	}

	// Build a header bar with the docs button on the right
	const header = document.createElement('div');
	header.className = 'cm-lsp-tooltip-header';

	const btn = document.createElement('a');
	btn.href = safeHref;
	btn.target = '_blank';
	btn.rel = 'noopener noreferrer';
	btn.textContent = 'Open docs';
	btn.className = 'cm-lsp-docs-btn';
	header.appendChild(btn);

	el.prepend(header);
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
	'.cm-tooltip.cm-tooltip-hover .cm-lsp-hover-tooltip': {
		maxWidth: '480px',
		maxHeight: '320px',
		overflowY: 'auto',
		fontSize: '13px',
		lineHeight: '1.5',
	},
	'.cm-lsp-tooltip-header': {
		display: 'flex',
		justifyContent: 'flex-end',
		marginBottom: '6px',
		paddingBottom: '6px',
		borderBottom: '1px solid var(--color-line)',
		position: 'sticky',
		top: '0',
		backgroundColor: 'var(--color-surface)',
	},
	'.cm-lsp-docs-btn': {
		display: 'inline-block',
		padding: '2px 10px',
		fontSize: '11px',
		fontWeight: '600',
		color: 'var(--color-accent)',
		backgroundColor: 'color-mix(in srgb, var(--color-accent) 12%, transparent)',
		border: '1px solid color-mix(in srgb, var(--color-accent) 40%, transparent)',
		borderRadius: '4px',
		textDecoration: 'none',
		cursor: 'pointer',
	},
	'.cm-lsp-docs-btn:hover': {
		backgroundColor: 'color-mix(in srgb, var(--color-accent) 22%, transparent)',
	},
	// Markdown content styling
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
