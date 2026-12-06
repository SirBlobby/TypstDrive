export interface SceneElement {
	id: string;
	version: number;
	versionNonce: number;
	index?: string | null;
	isDeleted?: boolean;
	[field: string]: unknown;
}

export function isNewer(candidate: SceneElement, current: SceneElement | undefined) {
	if (!current) return true;
	if (candidate.version !== current.version) return candidate.version > current.version;
	return candidate.versionNonce < current.versionNonce;
}

export function changedSince(elements: readonly SceneElement[], known: Map<string, number>): SceneElement[] {
	return elements.filter((element) => (known.get(element.id) ?? -1) < element.version);
}

export function byIndex(first: SceneElement, second: SceneElement) {
	const left = first.index ?? '';
	const right = second.index ?? '';
	if (left === right) return first.id < second.id ? -1 : first.id > second.id ? 1 : 0;
	return left < right ? -1 : 1;
}

export function merge(local: readonly SceneElement[], remote: readonly SceneElement[]): SceneElement[] {
	const merged = new Map(local.map((element) => [element.id, element]));
	for (const element of remote) {
		if (isNewer(element, merged.get(element.id))) merged.set(element.id, element);
	}
	return [...merged.values()].sort(byIndex);
}
