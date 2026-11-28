import { writable } from 'svelte/store';

export interface LspPolicy {
    enabled: boolean;
    max_sessions: number;
    max_sessions_per_user: number;
}

export const lspEnabledStore = writable(true);

async function request<Result>(url: string, method = 'GET', body?: LspPolicy): Promise<Result> {
    const res = await fetch(url, {
        method,
        headers: body === undefined ? undefined : { 'Content-Type': 'application/json' },
        body: body === undefined ? undefined : JSON.stringify(body)
    });
    if (!res.ok) throw new Error((await res.text().catch(() => '')) || 'Request failed');
    return res.json();
}

export async function loadLspPolicy() {
    try {
        const policy = await request<{ enabled: boolean }>('/api/lsp/policy');
        lspEnabledStore.set(policy.enabled);
    } catch {
        lspEnabledStore.set(true);
    }
}

export async function fetchLspAdminPolicy() {
    const policy = await request<LspPolicy>('/api/admin/lsp-policy');
    lspEnabledStore.set(policy.enabled);
    return policy;
}

export async function saveLspAdminPolicy(policy: LspPolicy) {
    const saved = await request<LspPolicy>('/api/admin/lsp-policy', 'PUT', policy);
    lspEnabledStore.set(saved.enabled);
    return saved;
}
