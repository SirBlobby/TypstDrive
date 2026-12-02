import DOMPurify from 'dompurify';
import { Marked } from 'marked';

export type ImageResolver = (href: string) => string | null;

const EXTERNAL_LINK = /^(?:[a-z][a-z0-9+.-]*:|\/|#)/i;

const SANITIZER_OPTIONS = {
	USE_PROFILES: { html: true },
	FORBID_TAGS: ['style', 'form', 'input', 'button', 'picture', 'source', 'video', 'audio', 'track'],
	FORBID_ATTR: ['style', 'srcset', 'poster', 'background']
};

const REMOTE_IMAGE_NOTE = 'Images from other websites are not loaded';

let hooksAdded = false;

function isLocalImageSource(source: string): boolean {
	if (source.startsWith('blob:') || source.startsWith('data:image/')) return true;
	if (!source.startsWith('/')) return false;
	try {
		return new URL(source, window.location.origin).origin === window.location.origin;
	} catch {
		return false;
	}
}

function addSanitizerHooks() {
	if (hooksAdded) return;
	DOMPurify.addHook('afterSanitizeAttributes', (node) => {
		if (node.tagName === 'A' && node.getAttribute('href')) {
			node.setAttribute('target', '_blank');
			node.setAttribute('rel', 'noopener noreferrer');
		}
		if (node.tagName === 'IMG' && !isLocalImageSource(node.getAttribute('src') ?? '')) {
			node.removeAttribute('src');
			node.setAttribute('title', REMOTE_IMAGE_NOTE);
		}
	});
	hooksAdded = true;
}

export function resolveRelativePath(fromFile: string, href: string): string | null {
	if (!href || EXTERNAL_LINK.test(href)) return null;
	const parts = fromFile.split('/').slice(0, -1);
	for (const segment of decodeURIComponent(href.split(/[?#]/)[0]).split('/')) {
		if (segment === '' || segment === '.') continue;
		if (segment === '..') {
			if (parts.length === 0) return null;
			parts.pop();
		} else {
			parts.push(segment);
		}
	}
	return parts.join('/');
}

export function sanitizeHtml(html: string): string {
	addSanitizerHooks();
	return DOMPurify.sanitize(html, SANITIZER_OPTIONS);
}

export function renderMarkdown(source: string, resolveImage?: ImageResolver): string {
	const parser = new Marked({
		gfm: true,
		async: false,
		walkTokens(token) {
			if (token.type !== 'image' || !resolveImage) return;
			const resolved = resolveImage(token.href);
			if (resolved) token.href = resolved;
		}
	});
	return sanitizeHtml(parser.parse(source, { async: false }));
}
