<script lang="ts">
	import { onMount } from 'svelte';
	import type { DrawingSession, DrawingFile } from '#lib/ts/drawing/session';
	import type { SceneElement } from '#lib/ts/drawing/elements';

	export interface DrawingExporter {
		svg(): Promise<string>;
		png(): Promise<Blob>;
		sceneJson(): string;
		importScene(text: string): void;
		svgOfScene(text: string): Promise<string>;
	}

	let { session, canEdit, dark, onReady }: {
		session: DrawingSession;
		canEdit: boolean;
		dark: boolean;
		onReady: (exporter: DrawingExporter) => void;
	} = $props();

	let host: HTMLDivElement;
	let render: (() => void) | null = null;

	$effect(() => {
		void canEdit;
		void dark;
		render?.();
	});

	onMount(() => {
		let root: { render(node: unknown): void; unmount(): void } | null = null;
		let disposed = false;
		(window as unknown as { EXCALIDRAW_ASSET_PATH: string }).EXCALIDRAW_ASSET_PATH = '/excalidraw/';
		(async () => {
			const [react, reactDom, excalidraw] = await Promise.all([import('react'), import('react-dom/client'), import('@excalidraw/excalidraw')]);
			await import('@excalidraw/excalidraw/index.css');
			if (disposed) return;
			const quiet = { captureUpdate: excalidraw.CaptureUpdateAction?.NEVER };
			let api: any = null;
			const initialScene = new Promise<Record<string, unknown>>((resolve) =>
				session.onSynced(() =>
					resolve({
						elements: session.storedElements(),
						files: Object.fromEntries(session.storedFiles().map((file) => [file.id, file])),
						scrollToContent: true
					})
				)
			);

			const visible = () => (api.getSceneElements() as SceneElement[]);
			const exporter: DrawingExporter = {
				async svg() {
					const svg = await excalidraw.exportToSvg({ elements: visible(), appState: { exportBackground: true, viewBackgroundColor: '#ffffff' }, files: api.getFiles() } as any);
					return svg.outerHTML;
				},
				async png() {
					return excalidraw.exportToBlob({ elements: visible(), appState: { exportBackground: true, viewBackgroundColor: '#ffffff' }, files: api.getFiles(), mimeType: 'image/png' } as any);
				},
				sceneJson() {
					return JSON.stringify({ type: 'excalidraw', version: 2, source: 'typserif', elements: visible(), appState: { viewBackgroundColor: '#ffffff' }, files: api.getFiles() }, null, 2);
				},
				async svgOfScene(text: string) {
					const scene = JSON.parse(text) as { elements?: SceneElement[]; files?: Record<string, DrawingFile> };
					const elements = (scene.elements ?? []).filter((element) => !element.isDeleted);
					const svg = await excalidraw.exportToSvg({ elements, appState: { exportBackground: true, viewBackgroundColor: '#ffffff' }, files: scene.files ?? {} } as any);
					return svg.outerHTML;
				},
				importScene(text: string) {
					const scene = JSON.parse(text) as { elements?: SceneElement[]; files?: Record<string, DrawingFile> };
					api.addFiles(Object.values(scene.files ?? {}));
					api.updateScene({ elements: [...api.getSceneElementsIncludingDeleted(), ...(scene.elements ?? [])], captureUpdate: excalidraw.CaptureUpdateAction?.IMMEDIATELY });
				}
			};

			root = reactDom.createRoot(host);
			render = () =>
				root?.render(
					react.createElement(excalidraw.Excalidraw, {
						excalidrawAPI: (instance: any) => {
							if (api) return;
							api = instance;
							initialScene.then(() =>
								session.attach({
									sceneElements: () => api.getSceneElementsIncludingDeleted(),
									replaceElements: (elements) => api.updateScene({ elements, ...quiet }),
									addFiles: (files) => api.addFiles(files),
									showCollaborators: (collaborators) => api.updateScene({ collaborators })
								})
							);
							onReady(exporter);
						},
						onChange: (elements: readonly SceneElement[], _appState: unknown, files: Record<string, DrawingFile>) => {
							if (canEdit && session.synced) session.sceneChanged(elements, files);
						},
						onPointerUpdate: ({ pointer, button }: { pointer: { x: number; y: number }; button: 'up' | 'down' }) => {
							session.pointerMoved(pointer, button, api?.getAppState().selectedElementIds ?? {});
						},
						initialData: initialScene,
						isCollaborating: true,
						viewModeEnabled: !canEdit,
						theme: dark ? 'dark' : 'light',
						UIOptions: { canvasActions: { loadScene: false, saveToActiveFile: false } }
					} as any)
				);
			render();
		})();
		return () => {
			disposed = true;
			render = null;
			root?.unmount();
		};
	});
</script>

<div bind:this={host} class="h-full w-full"></div>
