export const TYPSERIF_HOMEPAGE_CSS = `
:host {
  display: block;
  min-height: 100%;
  background: var(--color-surface-muted);
  color: var(--color-ink);
  font-family: var(--font-sans, Inter, system-ui, sans-serif);
  font-size: 15px;
  line-height: 1.55;
}
* { box-sizing: border-box; }
a { color: var(--color-accent); text-decoration: none; }
a:hover { text-decoration: underline; }
h1, h2, h3 { color: var(--color-ink); line-height: 1.2; letter-spacing: -0.01em; margin: 0 0 0.5rem; }
h1 { font-size: 2.4rem; font-weight: 700; }
h2 { font-size: 1.4rem; font-weight: 700; }
h3 { font-size: 1rem; font-weight: 600; }
p { margin: 0 0 0.75rem; }
code { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; font-size: 0.85em; background: var(--color-surface-sunken); padding: 0.1rem 0.35rem; border-radius: 0.2rem; }

.ts-page { max-width: 1080px; margin: 0 auto; padding: 0 1.5rem; }
.ts-section { padding: 2.5rem 0; }
.ts-muted { color: var(--color-ink-muted); }
.ts-small { font-size: 0.85rem; }

.ts-nav { background: var(--color-surface); border-bottom: 1px solid var(--color-line); }
.ts-nav .ts-page { display: flex; align-items: center; gap: 0.5rem; height: 56px; }
.ts-brand { display: flex; align-items: center; gap: 0.6rem; flex: 1; min-width: 0; font-weight: 700; color: var(--color-ink); }
.ts-brand span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.ts-nav .ts-button { flex-shrink: 0; white-space: nowrap; }
.ts-brand:hover { text-decoration: none; }
.ts-brand img { height: 28px; width: auto; flex-shrink: 0; }
@media (max-width: 640px) {
  .ts-nav .ts-page { gap: 0.25rem; padding: 0 1rem; }
  .ts-nav .ts-button { padding: 0.45rem 0.6rem; font-size: 0.8rem; }
  .ts-brand img { height: 24px; }
  .ts-hide-small { display: none; }
}

.ts-button { display: inline-flex; align-items: center; justify-content: center; gap: 0.4rem; padding: 0.55rem 1rem; border-radius: 0.25rem; font-size: 0.875rem; font-weight: 600; border: 1px solid transparent; cursor: pointer; transition: background-color 0.15s, opacity 0.15s; }
.ts-button:hover { text-decoration: none; }
.ts-button-primary { background: var(--color-accent); color: #fff; }
.ts-button-primary:hover { opacity: 0.9; }
.ts-button-secondary { background: var(--color-surface); color: var(--color-ink); border-color: var(--color-line); }
.ts-button-secondary:hover { background: var(--color-surface-sunken); }
.ts-button-ghost { color: var(--color-ink-muted); }
.ts-button-ghost:hover { background: var(--color-surface-sunken); color: var(--color-ink); }
.ts-actions { display: flex; flex-wrap: wrap; gap: 0.5rem; }

.ts-card { background: var(--color-surface); border: 1px solid var(--color-line); border-radius: 0.25rem; padding: 1.25rem; }
.ts-badge { display: inline-flex; align-items: center; gap: 0.35rem; font-size: 0.75rem; font-weight: 600; color: var(--color-accent); background: var(--color-accent-soft); padding: 0.2rem 0.5rem; border-radius: 0.2rem; }
.ts-icon { width: 2.25rem; height: 2.25rem; border-radius: 0.25rem; display: grid; place-items: center; background: var(--color-accent-soft); color: var(--color-accent); margin-bottom: 0.75rem; }

.ts-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 1rem; }
.ts-split { display: grid; grid-template-columns: 1.1fr 1fr; gap: 3rem; align-items: center; }
@media (max-width: 860px) { .ts-split { grid-template-columns: 1fr; } }

.ts-stats { display: grid; grid-template-columns: repeat(auto-fit, minmax(160px, 1fr)); background: var(--color-surface); border: 1px solid var(--color-line); border-radius: 0.25rem; overflow: hidden; }
.ts-stat { padding: 1.25rem; border-right: 1px solid var(--color-line); }
.ts-stat:last-child { border-right: 0; }
.ts-stat strong { display: block; font-size: 1.75rem; font-weight: 700; font-variant-numeric: tabular-nums; }
.ts-stat span { font-size: 0.85rem; color: var(--color-ink-muted); }

.ts-footer { border-top: 1px solid var(--color-line); padding: 1.5rem 0; font-size: 0.85rem; color: var(--color-ink-muted); }
.ts-footer .ts-page { display: flex; justify-content: space-between; flex-wrap: wrap; gap: 1rem; }

.ts-theme { display: contents; }
.ts-logo-dark { display: none; }
.ts-dark .ts-logo-light { display: none; }
.ts-dark .ts-logo-dark { display: block; }
`;

export function homepageBody(html: string, dark: boolean): string {
  return `<div class="ts-theme${dark ? ' ts-dark' : ''}">${html}</div>`;
}
