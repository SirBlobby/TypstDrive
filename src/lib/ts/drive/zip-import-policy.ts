import { writable } from 'svelte/store';

export interface ZipImportPolicy {
	enabled: boolean;
	max_files: number;
	max_file_mb: number;
	max_total_mb: number;
}

export const zipImportEnabledStore = writable(true);

const ADMIN_URL = '/api/admin/zip-import-policy';

async function readPolicy<Policy extends { enabled: boolean }>(res: Response): Promise<Policy> {
	if (!res.ok) throw new Error((await res.text().catch(() => '')) || 'Request failed');
	const policy: Policy = await res.json();
	zipImportEnabledStore.set(policy.enabled);
	return policy;
}

export async function loadZipImportPolicy() {
	try {
		await readPolicy(await fetch('/api/zip-import/policy'));
	} catch {
		zipImportEnabledStore.set(true);
	}
}

export async function fetchZipImportAdminPolicy() {
	return readPolicy<ZipImportPolicy>(await fetch(ADMIN_URL));
}

export async function saveZipImportAdminPolicy(policy: ZipImportPolicy) {
	return readPolicy<ZipImportPolicy>(await fetch(ADMIN_URL, { method: 'PUT', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(policy) }));
}
