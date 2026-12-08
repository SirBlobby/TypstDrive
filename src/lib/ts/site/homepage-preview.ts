import { homepageBody, TYPSERIF_HOMEPAGE_CSS } from './homepage-styles';

export type PreviewMode = 'light' | 'dark';

export type PreviewDevice = 'desktop' | 'tablet' | 'phone';

export const DEVICE_WIDTHS: Record<PreviewDevice, number> = { desktop: 1280, tablet: 820, phone: 390 };

const THEME_VARIABLES = [
	'--color-accent',
	'--color-accent-soft',
	'--color-ink',
	'--color-ink-muted',
	'--color-line',
	'--color-surface',
	'--color-surface-muted',
	'--color-surface-sunken',
	'--color-success',
	'--color-danger',
	'--font-sans'
];

export function themeVariables(mode: PreviewMode): string {
	const root = document.documentElement;
	const previousTheme = root.dataset.theme;
	const wasDark = root.classList.contains('dark');
	root.dataset.theme = mode;
	root.classList.toggle('dark', mode === 'dark');
	const styles = getComputedStyle(root);
	const declarations = THEME_VARIABLES.map((name) => `${name}: ${styles.getPropertyValue(name).trim()};`).join(' ');
	if (previousTheme === undefined) delete root.dataset.theme;
	else root.dataset.theme = previousTheme;
	root.classList.toggle('dark', wasDark);
	return `:root { ${declarations} color-scheme: ${mode}; }`;
}

export function previewDocument(html: string, mode: PreviewMode): string {
	const variables = themeVariables(mode);
	const base = TYPSERIF_HOMEPAGE_CSS.replaceAll(':host', 'body');
	const page = html.replaceAll(':host', 'body');
	return `<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><base target="_blank"><style>${variables} html, body { margin: 0; } ${base}</style></head><body>${homepageBody(page, mode === 'dark')}</body></html>`;
}
