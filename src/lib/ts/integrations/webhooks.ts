export type WebhookEventName = 'comment' | 'mention' | 'share' | 'created';

export interface Webhook {
    id: string;
    account_id: string;
    owner_name: string | null;
    name: string;
    url: string;
    secret: string;
    events: WebhookEventName[];
    enabled: boolean;
}

export interface WebhookDraft {
    account_id: string;
    name: string;
    url: string;
    events: WebhookEventName[];
    enabled: boolean;
}

export interface WebhookDelivery {
    event: string;
    status_code: number | null;
    error: string | null;
    attempts: number;
    created_at: string;
}

export const webhookEvents: { value: WebhookEventName; label: string; description: string }[] = [
    { value: 'comment', label: 'Comments', description: 'A comment or reply on an item that belongs to this account' },
    { value: 'mention', label: 'Mentions', description: 'Someone mentions you in a comment' },
    { value: 'share', label: 'Shares', description: 'A document or project is shared with you' },
    { value: 'created', label: 'New items', description: 'A document, drawing or project is created' }
];

async function request<T>(url: string, method = 'GET', body?: unknown): Promise<T> {
    const res = await fetch(url, {
        method,
        headers: body === undefined ? undefined : { 'Content-Type': 'application/json' },
        body: body === undefined ? undefined : JSON.stringify(body)
    });
    if (!res.ok) throw new Error((await res.text()) || 'Request failed');
    return res.status === 204 || res.status === 201 || res.status === 202 ? (undefined as T) : res.json();
}

export const fetchWebhooks = () => request<Webhook[]>('/api/webhooks');
export const createWebhook = (draft: WebhookDraft) => request<void>('/api/webhooks', 'POST', draft);
export const updateWebhook = (id: string, draft: WebhookDraft) => request<void>(`/api/webhooks/${encodeURIComponent(id)}`, 'PUT', draft);
export const deleteWebhook = (id: string) => request<void>(`/api/webhooks/${encodeURIComponent(id)}`, 'DELETE');
export const testWebhook = (id: string) => request<void>(`/api/webhooks/${encodeURIComponent(id)}/test`, 'POST');
export const fetchDeliveries = (id: string) => request<WebhookDelivery[]>(`/api/webhooks/${encodeURIComponent(id)}/deliveries`);

export function webhookStyle(url: string) {
    if (/^https:\/\/(discord|discordapp)\.com\/api\/webhooks\//i.test(url)) return 'Discord';
    if (/^https:\/\/hooks\.slack\.com\//i.test(url)) return 'Slack';
    return 'JSON';
}
