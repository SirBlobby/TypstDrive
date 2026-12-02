export interface LivePreviewPolicy {
	max_per_user: number;
	max_per_address: number;
}

const POLICY_URL = '/api/admin/live-preview-policy';

async function readPolicy(res: Response): Promise<LivePreviewPolicy> {
	if (!res.ok) throw new Error((await res.text().catch(() => '')) || 'Request failed');
	return res.json();
}

export async function fetchLivePreviewPolicy() {
	return readPolicy(await fetch(POLICY_URL));
}

export async function saveLivePreviewPolicy(policy: LivePreviewPolicy) {
	return readPolicy(await fetch(POLICY_URL, { method: 'PUT', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(policy) }));
}
