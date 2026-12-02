import type { ProjectFile } from './project-tree';

export type DraggedItem = { kind: 'file'; file: ProjectFile } | { kind: 'folder'; path: string };

export const TOP_LEVEL = '';

export function parentFolder(path: string) {
	const slash = path.lastIndexOf('/');
	return slash === -1 ? TOP_LEVEL : path.slice(0, slash);
}

function itemPath(item: DraggedItem) {
	return item.kind === 'file' ? item.file.path : item.path;
}

export function movedPath(item: DraggedItem, folder: string) {
	const name = itemPath(item).split('/').pop() ?? '';
	return folder ? `${folder}/${name}` : name;
}

export function canMoveInto(item: DraggedItem, folder: string, files: ProjectFile[]) {
	const path = itemPath(item);
	if (parentFolder(path) === folder) return false;
	if (item.kind === 'folder' && (folder === path || folder.startsWith(`${path}/`))) return false;
	const destination = movedPath(item, folder);
	return !files.some((file) => file.path === destination || file.path.startsWith(`${destination}/`));
}
