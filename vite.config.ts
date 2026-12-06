import tailwindcss from '@tailwindcss/vite';
import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';
import { fileURLToPath } from 'node:url';
import { usedIcons } from './build-tools/used-icons.ts';
import { excalidrawAssets } from './build-tools/excalidraw-assets.ts';

function useRunesOutsideLibraries({ filename }: { filename: string }) {
	const pathSegments = filename.toLowerCase().split(/[\\/]/);
	const isExternalLibrary = pathSegments.includes('node_modules');
	return isExternalLibrary ? undefined : true;
}

type SvelteKitPluginConfig = NonNullable<Parameters<typeof sveltekit>[0]>;

const contentSecurityPolicy: SvelteKitPluginConfig['csp'] = {
	mode: 'hash',
	directives: {
		'default-src': ['self'],
		'script-src': ['self'],
		'style-src': ['self', 'unsafe-inline', 'https://fonts.googleapis.com'],
		'font-src': ['self', 'data:', 'https://fonts.gstatic.com'],
		'img-src': ['self', 'data:', 'blob:', 'https:'],
		'connect-src': ['self', 'https://api.github.com'],
		'frame-src': ['self', 'blob:'],
		'worker-src': ['self', 'blob:'],
		'object-src': ['none'],
		'base-uri': ['self'],
		'form-action': ['self']
	}
};

const svelteKitOptions = {
	compilerOptions: {
		runes: useRunesOutsideLibraries
	},
	csp: contentSecurityPolicy,
	adapter: adapter({
		fallback: 'index.html',
		precompress: true
	}),
	prerender: {
		entries: ['*' as const],
		handleUnseenRoutes: 'ignore' as const
	}
};

export default defineConfig({
	plugins: [tailwindcss(), sveltekit(svelteKitOptions), usedIcons(fileURLToPath(new URL('./src', import.meta.url))), excalidrawAssets(fileURLToPath(new URL('./static', import.meta.url)))],
	server: {
		proxy: {
			'/api': { target: 'http://127.0.0.1:3000', ws: true },
			'/pdf': 'http://127.0.0.1:3000',
			'/image': 'http://127.0.0.1:3000',
			'/yjs': {
				target: 'ws://127.0.0.1:3000',
				ws: true,
			},
		},
	},
	build: {
		target: 'esnext'
	}
});
