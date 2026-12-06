import { EditorView } from '@codemirror/view';

const SURFACE = 'var(--editor-tooltip-surface, var(--color-surface))';
const BORDER = 'var(--editor-tooltip-border, var(--color-line))';
const CODE_SURFACE = `color-mix(in srgb, ${SURFACE} 94%, currentColor)`;

export const hoverTooltipTheme = EditorView.baseTheme({
	'.cm-tooltip.cm-tooltip-hover.cm-lsp-hover-host': {
		display: 'flex',
		flexDirection: 'column',
		maxWidth: 'min(520px, calc(100vw - 16px))',
		maxHeight: '340px',
		overflow: 'hidden',
		backgroundColor: SURFACE,
		border: `1px solid ${BORDER}`,
		borderRadius: '10px',
		boxShadow: '0 12px 32px rgb(0 0 0 / 0.32), 0 2px 8px rgb(0 0 0 / 0.16)'
	},
	'.cm-tooltip.cm-tooltip-hover .cm-lsp-hover-tooltip': {
		position: 'relative',
		display: 'flex',
		flexDirection: 'column',
		flex: '1 1 auto',
		minHeight: '0',
		padding: '0',
		overflow: 'hidden',
		backgroundColor: SURFACE,
		fontSize: '13px',
		lineHeight: '1.55'
	},
	'.cm-lsp-hover-tooltip .cm-lsp-hover-content': {
		flex: '0 1 auto',
		minWidth: '0',
		minHeight: '0',
		padding: '10px 14px 12px',
		overflow: 'auto',
		overscrollBehavior: 'contain',
		scrollbarWidth: 'thin'
	},
	'.cm-lsp-hover-tooltip .cm-lsp-hover-content > :first-child': { marginTop: '0' },
	'.cm-lsp-hover-tooltip .cm-lsp-hover-content > :last-child': { marginBottom: '0' },
	'.cm-lsp-hover-tooltip .cm-lsp-docs-link': {
		display: 'flex',
		flex: 'none',
		alignItems: 'center',
		gap: '6px',
		padding: '7px 14px',
		borderTop: `1px solid ${BORDER}`,
		color: 'var(--color-accent)',
		fontSize: '12px',
		fontWeight: '500',
		textDecoration: 'none'
	},
	'.cm-lsp-hover-tooltip .cm-lsp-docs-section': {
		marginLeft: 'auto',
		paddingLeft: '12px',
		minWidth: '0',
		overflow: 'hidden',
		textOverflow: 'ellipsis',
		whiteSpace: 'nowrap',
		color: 'var(--color-ink-muted)',
		fontWeight: '400'
	},
	'.cm-lsp-hover-tooltip .cm-lsp-docs-link:hover': {
		backgroundColor: `color-mix(in srgb, var(--color-accent) 12%, ${SURFACE})`
	},
	'.cm-lsp-hover-tooltip .cm-lsp-docs-link:focus-visible': {
		outline: '2px solid var(--color-accent)',
		outlineOffset: '-2px'
	},
	'.cm-lsp-hover-tooltip .cm-lsp-hover-content p': { margin: '8px 0' },
	'.cm-lsp-hover-tooltip .cm-lsp-hover-content pre': {
		margin: '8px 0',
		padding: '10px 12px',
		backgroundColor: CODE_SURFACE,
		border: `1px solid ${BORDER}`,
		borderRadius: '8px',
		overflowX: 'auto',
		scrollbarWidth: 'thin',
		fontSize: '12px',
		lineHeight: '1.6'
	},
	'.cm-lsp-hover-tooltip .cm-lsp-hover-content code': {
		fontFamily: 'monospace',
		fontSize: '12px',
		backgroundColor: CODE_SURFACE,
		padding: '1px 5px',
		borderRadius: '4px'
	},
	'.cm-lsp-hover-tooltip .cm-lsp-hover-content pre code': { backgroundColor: 'transparent', padding: '0' },
	'.cm-lsp-hover-tooltip .cm-lsp-hover-content a': { color: 'var(--color-accent)', textUnderlineOffset: '2px' },
	'.cm-lsp-hover-tooltip .cm-lsp-hover-content hr': { border: 'none', borderTop: `1px solid ${BORDER}`, margin: '10px 0' },
	'.cm-lsp-hover-content h1, .cm-lsp-hover-content h2, .cm-lsp-hover-content h3, .cm-lsp-hover-content h4': {
		margin: '12px 0 4px',
		fontSize: '13px',
		fontWeight: '600'
	}
});
