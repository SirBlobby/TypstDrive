import DOMPurify from 'dompurify';
import { renderTemplate, TemplateError } from './homepage-template';

export interface HomepageSettings {
	enabled: boolean;
	signed_in: 'drive' | 'homepage';
	html: string;
}

export interface HomepageView extends HomepageSettings {
	data: unknown;
}

const FORBIDDEN_TAGS = ['script', 'iframe', 'object', 'embed', 'form', 'input', 'button', 'textarea', 'select', 'base', 'meta', 'link'];

export function sanitizeHomepage(html: string): string {
	return DOMPurify.sanitize(html, { ADD_TAGS: ['style'], ADD_ATTR: ['target'], FORBID_TAGS: FORBIDDEN_TAGS, FORCE_BODY: true, WHOLE_DOCUMENT: false });
}

export function buildHomepage(template: string, data: unknown): { html: string; error: string | null } {
	try {
		return { html: sanitizeHomepage(renderTemplate(template, data)), error: null };
	} catch (error) {
		if (error instanceof TemplateError) return { html: '', error: error.message };
		throw error;
	}
}

async function readJson<Result>(response: Response): Promise<Result> {
	if (!response.ok) throw new Error((await response.text().catch(() => '')) || 'Request failed');
	return response.json();
}

export async function fetchHomepage() {
	return readJson<HomepageView>(await fetch('/api/homepage'));
}

export async function fetchHomepageSettings() {
	return readJson<HomepageSettings>(await fetch('/api/admin/homepage'));
}

export async function saveHomepageSettings(settings: HomepageSettings) {
	return readJson<HomepageSettings>(
		await fetch('/api/admin/homepage', { method: 'PUT', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(settings) })
	);
}

export const STARTER_HOMEPAGE = `<style>
  .hero { padding: 4.5rem 0; border-bottom: 1px solid var(--color-line); background: linear-gradient(180deg, var(--color-surface) 0%, var(--color-surface-muted) 100%); overflow: hidden; }
  .hero-brand { display: flex; align-items: center; gap: .75rem; margin-bottom: 1.5rem; }
  .hero-brand img { width: 48px; height: 48px; object-fit: contain; }
  .hero-brand strong { font-size: 1.1rem; }
  .hero h1 { font-size: clamp(2.2rem, 4.2vw, 3.3rem); line-height: 1.08; margin-bottom: 1rem; letter-spacing: -.025em; }
  .hero h1 em { font-style: normal; color: var(--color-accent); }
  .hero .lead { font-size: 1.1rem; max-width: 34rem; margin: 0 0 1.5rem; }
  .points { list-style: none; padding: 0; margin: 0 0 2rem; display: flex; flex-direction: column; gap: .5rem; }
  .points li { display: flex; align-items: center; gap: .5rem; font-size: .95rem; }
  .points svg { color: var(--color-accent); flex-shrink: 0; }
  .scene { position: relative; padding: 0 0 2.75rem; }
  .window { background: var(--color-surface); border: 1px solid var(--color-line); border-radius: .25rem; box-shadow: 0 28px 50px -28px rgba(0, 0, 0, .45); overflow: hidden; }
  .window-bar { display: flex; align-items: center; gap: .6rem; padding: .55rem .8rem; border-bottom: 1px solid var(--color-line); font-size: .78rem; }
  .window-bar .title { font-weight: 600; color: var(--color-ink); }
  .window-bar .spacer { flex: 1; }
  .people { display: flex; }
  .person { width: 1.5rem; height: 1.5rem; border-radius: 50%; display: grid; place-items: center; color: #fff; font: 700 .65rem/1 var(--font-sans, sans-serif); border: 2px solid var(--color-surface); margin-left: -.4rem; flex-shrink: 0; }
  .person:first-child { margin-left: 0; }
  .ana { background: #f97316; }
  .marco { background: #0ea5e9; }
  .jun { background: #a855f7; }
  .live { display: flex; align-items: center; gap: .35rem; color: var(--color-ink-muted); }
  .live::before { content: ""; width: .45rem; height: .45rem; border-radius: 50%; background: var(--color-success, #22c55e); animation: pulse 2s ease-in-out infinite; }
  .share { padding: .25rem .6rem; border-radius: .2rem; background: var(--color-accent); color: #fff; font-weight: 600; }
  .panes { display: grid; grid-template-columns: 1.05fr 1fr; min-height: 16rem; }
  .source { margin: 0; padding: .9rem .75rem; border-right: 1px solid var(--color-line); font: .7rem/1.85 ui-monospace, SFMono-Regular, Menlo, monospace; color: var(--color-ink); white-space: pre; overflow: hidden; }
  .source .line { display: block; }
  .source .number { display: inline-block; width: 1.4rem; color: var(--color-ink-muted); opacity: .6; user-select: none; }
  .source .key { color: var(--color-accent); font-weight: 600; }
  .preview-pane { padding: .9rem; background: var(--color-surface-sunken); }
  .sheet { background: #fff; color: #111; border-radius: .1rem; box-shadow: 0 6px 18px -10px rgba(0, 0, 0, .35); padding: 1.1rem 1.2rem; font-family: Georgia, "Times New Roman", serif; }
  .sheet h4 { margin: 0 0 .4rem; font-size: .95rem; }
  .sheet p { margin: 0 0 .4rem; font-size: .7rem; line-height: 1.65; color: #333; }
  .sheet .math { text-align: center; font-style: italic; }
  .select-ana { background: rgba(249, 115, 22, .22); }
  .note-marco { background: rgba(14, 165, 233, .16); border-bottom: 2px solid #0ea5e9; }
  .removed { color: #b91c1c; text-decoration: line-through; }
  .added { color: #15803d; text-decoration: underline; text-decoration-color: rgba(21, 128, 61, .5); }
  .typed { display: inline-block; vertical-align: bottom; overflow: hidden; width: 4ch; animation: type 7s steps(4, end) infinite; }
  .cursor { position: relative; display: inline-block; width: 2px; height: 1.1em; vertical-align: text-bottom; }
  .cursor::before { content: ""; position: absolute; inset: 0; background: var(--who); animation: blink 1.1s steps(1) infinite; }
  .cursor span { position: absolute; bottom: 100%; left: -1px; background: var(--who); color: #fff; font: 600 .58rem/1 var(--font-sans, sans-serif); padding: .18rem .32rem; border-radius: .15rem .15rem .15rem 0; white-space: nowrap; }
  .cursor.ana { --who: #f97316; }
  .cursor.jun { --who: #a855f7; }
  .cursor.marco { --who: #0ea5e9; }
  .float { position: absolute; background: var(--color-surface); color: var(--color-ink); border: 1px solid var(--color-line); border-radius: .25rem; box-shadow: 0 14px 30px -18px rgba(0, 0, 0, .5); padding: .6rem .75rem; font-size: .74rem; }
  .thread { right: -1.5rem; bottom: 0; width: 13rem; display: flex; flex-direction: column; gap: .5rem; animation: rise .6s ease-out 1.2s both; }
  .message { display: flex; gap: .5rem; align-items: flex-start; }
  .message .person { margin: 0; }
  .message b { display: block; font-size: .7rem; }
  .message p { margin: 0; color: var(--color-ink-muted); line-height: 1.4; }
  .message.reply { animation: rise .5s ease-out 2.4s both; }
  .thread-actions { display: flex; justify-content: space-between; font-size: .68rem; color: var(--color-ink-muted); }
  .thread-actions b { color: var(--color-accent); }
  .saved { left: -1.5rem; bottom: .35rem; display: flex; align-items: center; gap: .45rem; animation: rise .5s ease-out 3.4s both; }
  .saved svg { color: var(--color-accent); }
  @keyframes type { 0%, 15% { width: 0; } 45%, 100% { width: 4ch; } }
  @keyframes blink { 50% { opacity: 0; } }
  @keyframes pulse { 50% { opacity: .35; } }
  @keyframes rise { from { opacity: 0; transform: translateY(.6rem); } to { opacity: 1; transform: none; } }
  @media (prefers-reduced-motion: reduce) { .scene *, .scene *::before { animation: none !important; } }
  @media (max-width: 860px) { .panes { grid-template-columns: 1fr; } .source { border-right: 0; border-bottom: 1px solid var(--color-line); } .float { position: static; width: auto; margin-top: .75rem; } }
  .heading { margin-bottom: 1.5rem; }
  .heading p { margin: 0; }
  .features { grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); }
  .feature h3 { margin-top: .25rem; }
  .feature p { margin: 0; }
  .steps { counter-reset: step; }
  .step { position: relative; padding-top: 2.75rem; }
  .step::before { counter-increment: step; content: counter(step); position: absolute; top: 1.25rem; left: 1.25rem; width: 1.6rem; height: 1.6rem; border-radius: .2rem; display: grid; place-items: center; font-size: .8rem; font-weight: 700; color: #fff; background: var(--color-accent); }
  .step h3 { margin-top: .5rem; }
  .step p { margin: 0; }
  .sample { display: grid; grid-template-columns: 1fr 1fr; gap: 1rem; }
  @media (max-width: 760px) { .sample { grid-template-columns: 1fr; } }
  .source, .result { padding: 0; overflow: hidden; }
  .label { display: block; padding: .55rem 1rem; border-bottom: 1px solid var(--color-line); font-size: .75rem; font-weight: 600; color: var(--color-ink-muted); text-transform: uppercase; letter-spacing: .04em; }
  .source pre { margin: 0; padding: 1rem; font: .82rem/1.7 ui-monospace, SFMono-Regular, Menlo, monospace; color: var(--color-ink); white-space: pre-wrap; }
  .source .key { color: var(--color-accent); font-weight: 600; }
  .source .comment { color: var(--color-ink-muted); }
  .result .page { margin: 1rem; padding: 1.5rem 1.75rem; background: #fff; color: #111; border-radius: .1rem; box-shadow: 0 4px 14px -8px rgba(0, 0, 0, .4); font-family: Georgia, "Times New Roman", serif; }
  .result .page h4 { font-size: 1.15rem; margin: 0 0 .6rem; }
  .result .page p { font-size: .85rem; line-height: 1.6; margin: 0 0 .6rem; color: #222; }
  .result .page .equation { text-align: center; font-style: italic; margin: .8rem 0; font-size: .95rem; }
  .chips { display: flex; flex-wrap: wrap; gap: .5rem; }
  .chip { display: inline-flex; align-items: center; gap: .45rem; padding: .45rem .8rem; border: 1px solid var(--color-line); border-radius: .2rem; background: var(--color-surface); font-size: .88rem; }
  .chip b { color: var(--color-accent); font-weight: 600; }
  .welcome { display: flex; align-items: center; justify-content: space-between; gap: 1.5rem; flex-wrap: wrap; }
  .repos { display: grid; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); gap: 1rem; }
  .repo { display: flex; flex-direction: column; gap: .5rem; color: var(--color-ink); }
  .repo:hover { text-decoration: none; border-color: var(--color-accent); }
  .repo .name { display: flex; align-items: center; gap: .5rem; font-weight: 600; }
  .repo p { margin: 0; }
  .repo .link { font-size: .85rem; color: var(--color-accent); }
  .footer-links { display: flex; gap: 1rem; flex-wrap: wrap; }
  .chip svg { color: var(--color-accent); flex-shrink: 0; }
  .step .ts-icon { position: absolute; top: 1rem; right: 1rem; margin: 0; }
  .figure { margin: .9rem 0 .4rem; }
  .figure svg { display: block; width: 100%; height: auto; }
  .figure .caption { text-align: center; font-size: .75rem; color: #444; margin-top: .3rem; }
  .chart-card { padding: 0; overflow: hidden; }
  .chart-card .chart { padding: 1rem 1.25rem; }
  .chart-card svg { display: block; width: 100%; height: auto; }
  .chart-card .caption { font-size: .8rem; color: var(--color-ink-muted); text-align: center; margin: .5rem 0 0; }
  .footer-links a { color: var(--color-ink-muted); }
  .footer-links a:hover { color: var(--color-ink); }
  .welcome p { margin: 0; }
</style>

<nav class="ts-nav">
  <div class="ts-page">
    <a class="ts-brand" href="/">
      <img class="ts-logo-light" src="{{data.site.logo_url}}" alt="">
      <img class="ts-logo-dark" src="{{data.site.dark_logo_url}}" alt="">
      <span>{{data.site.name}}</span>
    </a>
    <a class="ts-button ts-button-ghost" href="https://sirblobby.github.io/Typserif/" target="_blank" rel="noopener" title="Documentation" aria-label="Documentation"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20"/><path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z"/></svg><span class="ts-hide-small">Docs</span></a>
    <a class="ts-button ts-button-ghost" href="https://github.com/SirBlobby/Typserif" target="_blank" rel="noopener" title="GitHub" aria-label="GitHub"><svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 .5C5.65.5.5 5.65.5 12c0 5.08 3.29 9.39 7.86 10.91.58.11.79-.25.79-.56v-1.97c-3.2.7-3.87-1.54-3.87-1.54-.52-1.33-1.28-1.68-1.28-1.68-1.05-.72.08-.7.08-.7 1.16.08 1.77 1.19 1.77 1.19 1.03 1.77 2.7 1.26 3.36.96.1-.75.4-1.26.73-1.55-2.55-.29-5.24-1.28-5.24-5.69 0-1.26.45-2.29 1.19-3.09-.12-.29-.52-1.46.11-3.05 0 0 .97-.31 3.18 1.18a11 11 0 0 1 5.79 0c2.21-1.49 3.18-1.18 3.18-1.18.63 1.59.23 2.76.11 3.05.74.8 1.19 1.83 1.19 3.09 0 4.42-2.69 5.39-5.26 5.68.41.36.78 1.06.78 2.14v3.17c0 .31.21.67.8.56A11.5 11.5 0 0 0 23.5 12C23.5 5.65 18.35.5 12 .5z"/></svg><span class="ts-hide-small">GitHub</span></a>
    <a class="ts-button ts-button-ghost" href="{{data.site.sign_in_url}}">Sign in</a>
    {{#if data.site.registration_open}}<a class="ts-button ts-button-primary" href="{{data.site.register_url}}">Get started</a>{{/if}}
  </div>
</nav>

<main>
  <section class="hero">
    <div class="ts-page ts-split">
      <div>
        <div class="hero-brand">
          <img class="ts-logo-light" src="{{data.site.logo_url}}" alt="">
          <img class="ts-logo-dark" src="{{data.site.dark_logo_url}}" alt="">
          <strong>{{data.site.name}}</strong>
        </div>
        <h1>Write beautiful documents, <em>together</em></h1>
        <p class="lead ts-muted">{{data.site.tagline}}</p>
        <ul class="points">
          <li><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 6 9 17l-5-5"/></svg> Live cursors and selections for everyone in the document</li>
          <li><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 6 9 17l-5-5"/></svg> Comments and tracked suggestions to accept or reject</li>
          <li><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 6 9 17l-5-5"/></svg> Every change saved to the history, ready to restore</li>
        </ul>
        <div class="ts-actions">
          <a class="ts-button ts-button-primary" href="{{data.site.sign_in_url}}"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M15 3h4a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-4"/><path d="m10 17 5-5-5-5"/><path d="M15 12H3"/></svg> Sign in</a>
          {{#if data.site.registration_open}}<a class="ts-button ts-button-secondary" href="{{data.site.register_url}}"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M19 8v6M22 11h-6"/></svg> Create an account</a>{{/if}}
        </div>
        {{#if data.site.login_message}}<p class="ts-muted ts-small" style="margin: 1.25rem 0 0">{{data.site.login_message}}</p>{{/if}}
      </div>
      <div class="scene" aria-hidden="true">
        <div class="window">
          <div class="window-bar">
            <span class="title">heat-equation.typ</span>
            <span class="spacer"></span>
            <span class="people"><span class="person ana">A</span><span class="person marco">M</span><span class="person jun">J</span></span>
            <span class="live">3 editing</span>
            <span class="share">Share</span>
          </div>
          <div class="panes">
<pre class="source"><span class="line"><span class="number">1</span><span class="key">=</span> Heat in a thin rod</span><span class="line"><span class="number">2</span></span><span class="line"><span class="number">3</span>The temperature <span class="key">$u(x, t)$</span></span><span class="line"><span class="number">4</span>along the rod <span class="select-ana">follows the</span></span><span class="line"><span class="number">5</span><span class="select-ana">heat equation</span><span class="cursor ana"><span>Ana</span></span>:</span><span class="line"><span class="number">6</span></span><span class="line"><span class="number">7</span><span class="key">$ (partial u)/(partial t)</span></span><span class="line"><span class="number">8</span><span class="key">  = alpha nabla^2 u $</span></span><span class="line"><span class="number">9</span></span><span class="line"><span class="number">10</span>Heat flows from <span class="removed">hot</span> <span class="added typed">warm</span><span class="cursor jun"><span>Jun</span></span></span><span class="line"><span class="number">11</span>to cold parts of the rod.</span><span class="line"><span class="number">12</span><span class="note-marco">First described by</span></span><span class="line"><span class="number">13</span><span class="note-marco">Fourier <span class="key">@fourier1822</span></span><span class="cursor marco"><span>Marco</span></span></span></pre>
            <div class="preview-pane">
              <div class="sheet">
                <h4>Heat in a thin rod</h4>
                <p>The temperature <i>u</i>(<i>x</i>, <i>t</i>) along the rod <span class="select-ana">follows the heat equation</span>:</p>
                <p class="math">&part;u / &part;t = &alpha; &nabla;&sup2;u</p>
                <p>Heat flows from <span class="removed">hot</span> <span class="added">warm</span> to cold parts of the rod.</p>
                <p><span class="note-marco">First described by Fourier [1].</span></p>
              </div>
            </div>
          </div>
        </div>
        <div class="float thread">
          <div class="message">
            <span class="person marco">M</span>
            <div><b>Marco</b><p>Can we cite the original paper here?</p></div>
          </div>
          <div class="message reply">
            <span class="person ana">A</span>
            <div><b>Ana</b><p>Added it from our team library.</p></div>
          </div>
          <div class="thread-actions"><span>Reply</span><b>Resolve</b></div>
        </div>
        <div class="float saved"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 3v5h5"/><path d="M3.05 13A9 9 0 1 0 6 5.3L3 8"/><path d="M12 7v5l4 2"/></svg> Saved to history, version 12</div>
      </div>
    </div>
  </section>

  <section class="ts-section">
    <div class="ts-page">
      <div class="heading">
        <h2>Everything for your documents</h2>
        <p class="ts-muted">Write, review, cite and share in one place, from a letter to a book.</p>
      </div>
      <div class="ts-grid features">
        <div class="ts-card feature">
          <div class="ts-icon"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M17 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M23 21v-2a4 4 0 0 0-3-3.87M16 3.13a4 4 0 0 1 0 7.75"/></svg></div>
          <h3>Write together</h3>
          <p class="ts-muted ts-small">Live cursors, presence and follow mode. Changes merge instantly, even after a dropped connection.</p>
        </div>
        <div class="ts-card feature">
          <div class="ts-icon"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M13 2 3 14h9l-1 8 10-12h-9l1-8z"/></svg></div>
          <h3>Instant preview</h3>
          <p class="ts-muted ts-small">The PDF updates as you type. Click the preview to jump to the source, or type straight into it.</p>
        </div>
        <div class="ts-card feature">
          <div class="ts-icon"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/></svg></div>
          <h3>Comments and suggestions</h3>
          <p class="ts-muted ts-small">Discuss a passage in threads, suggest changes and accept or reject them, like a shared doc.</p>
        </div>
        <div class="ts-card feature">
          <div class="ts-icon"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 3v5h5"/><path d="M3.05 13A9 9 0 1 0 6 5.3L3 8"/><path d="M12 7v5l4 2"/></svg></div>
          <h3>Version history</h3>
          <p class="ts-muted ts-small">Every session is saved. Compare versions side by side and restore any of them.</p>
        </div>
        <div class="ts-card feature">
          <div class="ts-icon"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><path d="M14 2v6h6"/></svg></div>
          <h3>Typst and LaTeX</h3>
          <p class="ts-muted ts-small">Write in Typst or LaTeX, in single documents or projects with many files and folders.</p>
        </div>
        <div class="ts-card feature">
          <div class="ts-icon"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 20h9"/><path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4z"/></svg></div>
          <h3>Drawings</h3>
          <p class="ts-muted ts-small">Sketch diagrams together with Excalidraw and use them as images in any document.</p>
        </div>
        <div class="ts-card feature">
          <div class="ts-icon"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20"/><path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z"/></svg></div>
          <h3>Reference library</h3>
          <p class="ts-muted ts-small">Keep your references in one place, import from Zotero or BibTeX, and cite them anywhere.</p>
        </div>
        <div class="ts-card feature">
          <div class="ts-icon"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 7V4h16v3"/><path d="M9 20h6"/><path d="M12 4v16"/></svg></div>
          <h3>Fonts</h3>
          <p class="ts-muted ts-small">Upload font families or add them from Google Fonts, for you, your team or the whole server.</p>
        </div>
        <div class="ts-card feature">
          <div class="ts-icon"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16z"/><path d="m3.3 7 8.7 5 8.7-5"/><path d="M12 22V12"/></svg></div>
          <h3>Packages and templates</h3>
          <p class="ts-muted ts-small">Publish reusable packages and start new work from templates shared on this server.</p>
        </div>
        <div class="ts-card feature">
          <div class="ts-icon"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="3" width="20" height="14" rx="1"/><path d="M8 21h8M12 17v4"/></svg></div>
          <h3>Present and publish</h3>
          <p class="ts-muted ts-small">Present documents as slides with a speaker view, or share public links that stay up to date.</p>
        </div>
        <div class="ts-card feature">
          <div class="ts-icon"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M8 12h8M12 8v8"/></svg></div>
          <h3>Team spaces</h3>
          <p class="ts-muted ts-small">Give a team its own drive, members and roles, with shared fonts, references and packages.</p>
        </div>
        <div class="ts-card feature">
          <div class="ts-icon"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="18" cy="18" r="3"/><circle cx="6" cy="6" r="3"/><path d="M6 21V9a9 9 0 0 0 9 9"/></svg></div>
          <h3>Git and the desktop app</h3>
          <p class="ts-muted ts-small">Sync projects with GitHub or GitLab, and keep writing offline with the desktop app.</p>
        </div>
      </div>
    </div>
  </section>

  <section class="ts-section">
    <div class="ts-page">
      <div class="heading">
        <h2>How it works</h2>
        <p class="ts-muted">From an empty page to a finished PDF in three steps.</p>
      </div>
      <div class="ts-grid steps">
        <div class="ts-card step">
          <div class="ts-icon"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 5v14M5 12h14"/></svg></div>
          <h3>Create</h3>
          <p class="ts-muted ts-small">Start a document or a project in your drive, from scratch or from a template. Pick Typst or LaTeX.</p>
        </div>
        <div class="ts-card step">
          <div class="ts-icon"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 20h9"/><path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4z"/></svg></div>
          <h3>Write and review</h3>
          <p class="ts-muted ts-small">Write with live preview, invite people to edit or comment, and keep every version in the history.</p>
        </div>
        <div class="ts-card step">
          <div class="ts-icon"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"/><path d="m16 6-4-4-4 4"/><path d="M12 2v13"/></svg></div>
          <h3>Share</h3>
          <p class="ts-muted ts-small">Download a PDF, present it as slides, or share a public link that always shows the latest version.</p>
        </div>
      </div>
    </div>
  </section>

  <section class="ts-section">
    <div class="ts-page">
      <div class="heading">
        <h2>Simple markup, beautiful results</h2>
        <p class="ts-muted">Typst is a modern typesetting language: as powerful as LaTeX, much easier to read.</p>
      </div>
      <div class="sample">
        <div class="ts-card source">
          <span class="label">main.typ</span>
<pre><span class="key">#set</span> page(paper: "a4")
<span class="key">#set</span> text(font: "Libertinus Serif")

= Heat in a thin rod

The temperature <span class="key">$u(x, t)$</span> follows
the heat equation:

<span class="key">$ (partial u) / (partial t) = alpha nabla^2 u $</span>

<span class="comment">// Figures, tables and citations too</span>
<span class="key">#figure</span>(image("rod.svg"))</pre>
        </div>
        <div class="ts-card result">
          <span class="label">Preview</span>
          <div class="page">
            <h4>Heat in a thin rod</h4>
            <p>The temperature <i>u</i>(<i>x</i>, <i>t</i>) follows the heat equation:</p>
            <p class="equation">&part;u / &part;t = &alpha; &nabla;&sup2;u</p>
            <div class="figure">
              <svg viewBox="0 0 320 170" role="img" aria-label="Temperature along the rod at three times">
                <g stroke="#ccc" stroke-width="0.6"><line x1="40" y1="20" x2="300" y2="20"/><line x1="40" y1="60" x2="300" y2="60"/><line x1="40" y1="100" x2="300" y2="100"/></g>
                <line x1="40" y1="140" x2="300" y2="140" stroke="#222" stroke-width="1"/>
                <line x1="40" y1="140" x2="40" y2="14" stroke="#222" stroke-width="1"/>
                <g font-size="9" fill="#333" font-family="Georgia, serif">
                  <text x="34" y="143" text-anchor="end">0</text><text x="34" y="103" text-anchor="end">25</text><text x="34" y="63" text-anchor="end">50</text><text x="34" y="23" text-anchor="end">75</text>
                  <text x="40" y="153" text-anchor="middle">0</text><text x="170" y="153" text-anchor="middle">0.5</text><text x="300" y="153" text-anchor="middle">1</text>
                  <text x="170" y="166" text-anchor="middle" font-style="italic">x</text>
                </g>
                <path d="M40 140 C 90 140, 120 20, 170 20 S 250 140, 300 140" fill="none" stroke="#4f46e5" stroke-width="2"/>
                <path d="M40 140 C 95 140, 125 62, 170 62 S 245 140, 300 140" fill="none" stroke="#0ea5e9" stroke-width="2"/>
                <path d="M40 140 C 100 140, 130 98, 170 98 S 240 140, 300 140" fill="none" stroke="#14b8a6" stroke-width="2"/>
                <g font-size="8.5" font-family="Georgia, serif" fill="#333">
                  <rect x="226" y="18" width="70" height="42" fill="#fff" stroke="#ddd"/>
                  <line x1="232" y1="28" x2="246" y2="28" stroke="#4f46e5" stroke-width="2"/><text x="250" y="31">t = 0</text>
                  <line x1="232" y1="39" x2="246" y2="39" stroke="#0ea5e9" stroke-width="2"/><text x="250" y="42">t = 0.1</text>
                  <line x1="232" y1="50" x2="246" y2="50" stroke="#14b8a6" stroke-width="2"/><text x="250" y="53">t = 0.3</text>
                </g>
              </svg>
              <div class="caption">Figure 1: Temperature along the rod.</div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </section>

  <section class="ts-section">
    <div class="ts-page">
      <div class="heading">
        <h2>LaTeX works too</h2>
        <p class="ts-muted">Write LaTeX documents and projects with the same live preview, collaboration and history. BibTeX references and LaTeX packages are ready to use.</p>
      </div>
      <div class="sample">
        <div class="ts-card source">
          <span class="label">main.tex</span>
<pre><span class="key">\\documentclass</span>{article}
<span class="key">\\usepackage</span>{amsmath}

<span class="key">\\begin</span>{document}
<span class="key">\\section</span>{Energy}

Mass and energy are related by
<span class="key">\\begin</span>{equation}
  E = mc^2
<span class="key">\\end</span>{equation}
as shown by Einstein~<span class="key">\\cite</span>{einstein1905}.

<span class="key">\\bibliography</span>{references}
<span class="key">\\end</span>{document}</pre>
        </div>
        <div class="ts-card result">
          <span class="label">Preview</span>
          <div class="page">
            <h4>1&nbsp;&nbsp;Energy</h4>
            <p>Mass and energy are related by</p>
            <p class="equation">E = mc&sup2;&emsp;&emsp;(1)</p>
            <p>as shown by Einstein [1].</p>
            <p style="font-weight:700;margin-top:1rem">References</p>
            <p style="font-size:.78rem">[1] A. Einstein. Does the inertia of a body depend upon its energy content? <i>Annalen der Physik</i>, 1905.</p>
          </div>
        </div>
      </div>
    </div>
  </section>

  <section class="ts-section">
    <div class="ts-page">
      <div class="heading">
        <h2>Data to figures</h2>
        <p class="ts-muted">Plot data straight from a CSV file with a Typst package. The chart changes when the data does.</p>
      </div>
      <div class="sample">
        <div class="ts-card source">
          <span class="label">chart.typ</span>
<pre><span class="key">#import</span> "@preview/lilaq:0.4.0" as lq

<span class="key">#let</span> data = csv("downloads.csv")
<span class="key">#let</span> counts = data.map(row => float(row.at(1)))

<span class="key">#figure</span>(
  lq.diagram(lq.bar(range(counts.len()), counts)),
  caption: [Downloads per month],
)</pre>
        </div>
        <div class="ts-card chart-card">
          <span class="label">Preview</span>
          <div class="chart">
            <svg viewBox="0 0 320 180" role="img" aria-label="Example bar chart of downloads per month">
            <g stroke="var(--color-line)" stroke-width="1"><line x1="36" y1="30" x2="310" y2="30"/><line x1="36" y1="90" x2="310" y2="90"/></g>
            <line x1="36" y1="150" x2="310" y2="150" stroke="var(--color-ink-muted)" stroke-width="1"/>
            <g font-size="10" fill="var(--color-ink-muted)"><text x="30" y="153" text-anchor="end">0</text><text x="30" y="93" text-anchor="end">50</text><text x="30" y="33" text-anchor="end">100</text></g>
            <rect x="50" y="92" width="28" height="57" fill="var(--color-accent)" opacity="0.55"/>
            <text x="64" y="166" text-anchor="middle" font-size="10" fill="var(--color-ink-muted)">Jan</text>
            <rect x="94" y="75" width="28" height="74" fill="var(--color-accent)" opacity="0.62"/>
            <text x="108" y="166" text-anchor="middle" font-size="10" fill="var(--color-ink-muted)">Feb</text>
            <rect x="138" y="84" width="28" height="66" fill="var(--color-accent)" opacity="0.70"/>
            <text x="152" y="166" text-anchor="middle" font-size="10" fill="var(--color-ink-muted)">Mar</text>
            <rect x="182" y="54" width="28" height="96" fill="var(--color-accent)" opacity="0.78"/>
            <text x="196" y="166" text-anchor="middle" font-size="10" fill="var(--color-ink-muted)">Apr</text>
            <rect x="226" y="34" width="28" height="115" fill="var(--color-accent)" opacity="0.85"/>
            <text x="240" y="166" text-anchor="middle" font-size="10" fill="var(--color-ink-muted)">May</text>
            <rect x="270" y="44" width="28" height="105" fill="var(--color-accent)" opacity="0.93"/>
            <text x="284" y="166" text-anchor="middle" font-size="10" fill="var(--color-ink-muted)">Jun</text>
            </svg>
            <p class="caption">Figure 2: Downloads per month (example data).</p>
          </div>
        </div>
      </div>
    </div>
  </section>

  <section class="ts-section">
    <div class="ts-page">
      <div class="heading">
        <h2>Made for</h2>
        <p class="ts-muted">Anyone who writes documents that need to look right.</p>
      </div>
      <div class="ts-grid">
        <div class="ts-card">
          <div class="ts-icon"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M22 10 12 5 2 10l10 5 10-5z"/><path d="M6 12v5c3 3 9 3 12 0v-5"/></svg></div>
          <h3>Students</h3>
          <p class="ts-muted ts-small" style="margin: 0">Homework, lab reports and theses with clean math, figures and a bibliography that formats itself.</p>
        </div>
        <div class="ts-card">
          <div class="ts-icon"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 3h6M10 3v6L4 20a1 1 0 0 0 .9 1.5h14.2A1 1 0 0 0 20 20L14 9V3"/><path d="M7 15h10"/></svg></div>
          <h3>Researchers</h3>
          <p class="ts-muted ts-small" style="margin: 0">Papers with co-authors, a shared reference library and journal templates, in Typst or LaTeX.</p>
        </div>
        <div class="ts-card">
          <div class="ts-icon"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M17 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M23 21v-2a4 4 0 0 0-3-3.87M16 3.13a4 4 0 0 1 0 7.75"/></svg></div>
          <h3>Teams</h3>
          <p class="ts-muted ts-small" style="margin: 0">Shared spaces with their own documents, fonts, references and packages, and roles for who can change what.</p>
        </div>
      </div>
    </div>
  </section>

  <section class="ts-section">
    <div class="ts-page">
      <div class="heading">
        <h2>Works with what you use</h2>
        <p class="ts-muted">Bring your references, fonts and repositories along.</p>
      </div>
      <div class="chips">
        <span class="chip"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="18" cy="18" r="3"/><circle cx="6" cy="6" r="3"/><path d="M6 21V9a9 9 0 0 0 9 9"/></svg><b>GitHub and GitLab</b></span>
        <span class="chip"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20"/><path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z"/></svg><b>Zotero</b></span>
        <span class="chip"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><path d="M14 2v6h6"/></svg><b>BibTeX, RIS and CSL JSON</b></span>
        <span class="chip"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 7V4h16v3"/><path d="M9 20h6"/><path d="M12 4v16"/></svg><b>Google Fonts</b></span>
        <span class="chip"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 20h9"/><path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4z"/></svg><b>Excalidraw</b></span>
        <span class="chip"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16z"/></svg><b>Typst Universe</b></span>
        <span class="chip"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="2" y="3" width="20" height="14" rx="1"/><path d="M8 21h8M12 17v4"/></svg><b>Desktop app</b></span>
        <span class="chip"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m16 18 6-6-6-6M8 6l-6 6 6 6"/></svg><b>Render API</b></span>
      </div>
    </div>
  </section>

  <section class="ts-section">
    <div class="ts-page">
      <div class="heading">
        <h2>Open source</h2>
        <p class="ts-muted">Typserif is free and open source. Read the docs and the code, report issues or run your own server.</p>
      </div>
      <div class="repos">
        <a class="ts-card repo" href="https://github.com/SirBlobby/Typserif" target="_blank" rel="noopener">
          <span class="name"><svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 .5C5.65.5.5 5.65.5 12c0 5.08 3.29 9.39 7.86 10.91.58.11.79-.25.79-.56v-1.97c-3.2.7-3.87-1.54-3.87-1.54-.52-1.33-1.28-1.68-1.28-1.68-1.05-.72.08-.7.08-.7 1.16.08 1.77 1.19 1.77 1.19 1.03 1.77 2.7 1.26 3.36.96.1-.75.4-1.26.73-1.55-2.55-.29-5.24-1.28-5.24-5.69 0-1.26.45-2.29 1.19-3.09-.12-.29-.52-1.46.11-3.05 0 0 .97-.31 3.18 1.18a11 11 0 0 1 5.79 0c2.21-1.49 3.18-1.18 3.18-1.18.63 1.59.23 2.76.11 3.05.74.8 1.19 1.83 1.19 3.09 0 4.42-2.69 5.39-5.26 5.68.41.36.78 1.06.78 2.14v3.17c0 .31.21.67.8.56A11.5 11.5 0 0 0 23.5 12C23.5 5.65 18.35.5 12 .5z"/></svg> Typserif</span>
          <p class="ts-muted ts-small">The web app and server: editor, drive, collaboration, compiling and everything on this site.</p>
          <span class="link">github.com/SirBlobby/Typserif</span>
        </a>
        <a class="ts-card repo" href="https://github.com/SirBlobby/typserif-desktop" target="_blank" rel="noopener">
          <span class="name"><svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 .5C5.65.5.5 5.65.5 12c0 5.08 3.29 9.39 7.86 10.91.58.11.79-.25.79-.56v-1.97c-3.2.7-3.87-1.54-3.87-1.54-.52-1.33-1.28-1.68-1.28-1.68-1.05-.72.08-.7.08-.7 1.16.08 1.77 1.19 1.77 1.19 1.03 1.77 2.7 1.26 3.36.96.1-.75.4-1.26.73-1.55-2.55-.29-5.24-1.28-5.24-5.69 0-1.26.45-2.29 1.19-3.09-.12-.29-.52-1.46.11-3.05 0 0 .97-.31 3.18 1.18a11 11 0 0 1 5.79 0c2.21-1.49 3.18-1.18 3.18-1.18.63 1.59.23 2.76.11 3.05.74.8 1.19 1.83 1.19 3.09 0 4.42-2.69 5.39-5.26 5.68.41.36.78 1.06.78 2.14v3.17c0 .31.21.67.8.56A11.5 11.5 0 0 0 23.5 12C23.5 5.65 18.35.5 12 .5z"/></svg> Typserif Desktop</span>
          <p class="ts-muted ts-small">The desktop app for Linux, Windows and macOS. Write offline and sync with this server when you are back online.</p>
          <span class="link">github.com/SirBlobby/typserif-desktop</span>
        </a>
        <a class="ts-card repo" href="https://sirblobby.github.io/Typserif/" target="_blank" rel="noopener">
          <span class="name"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20"/><path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z"/></svg> Documentation</span>
          <p class="ts-muted ts-small">Guides for writing, sharing and running your own server, and step-by-step lessons for Typst and LaTeX.</p>
          <span class="link">sirblobby.github.io/Typserif</span>
        </a>
      </div>
    </div>
  </section>

  <section class="ts-section">
    <div class="ts-page">
      <div class="ts-card welcome">
        <div>
          <h2>Ready to write?</h2>
          <p class="ts-muted">Sign in to open your drive{{#if data.site.registration_open}}, or create an account in a minute{{/if}}.</p>
        </div>
        <div class="ts-actions">
          <a class="ts-button ts-button-primary" href="{{data.site.sign_in_url}}"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M15 3h4a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-4"/><path d="m10 17 5-5-5-5"/><path d="M15 12H3"/></svg> Sign in</a>
          {{#if data.site.registration_open}}<a class="ts-button ts-button-secondary" href="{{data.site.register_url}}"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M19 8v6M22 11h-6"/></svg> Create an account</a>{{/if}}
        </div>
      </div>
    </div>
  </section>
</main>

<footer class="ts-footer">
  <div class="ts-page">
    <span>{{data.site.name}} · Typserif {{data.site.version}}</span>
    <span class="footer-links">
      <a href="https://sirblobby.github.io/Typserif/" target="_blank" rel="noopener">Documentation</a>
      <a href="https://github.com/SirBlobby/Typserif" target="_blank" rel="noopener">GitHub</a>
      <a href="https://github.com/SirBlobby/typserif-desktop" target="_blank" rel="noopener">Desktop app</a>
    </span>
  </div>
</footer>
`;
