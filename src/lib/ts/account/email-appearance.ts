export type EmailMode = 'auto' | 'light' | 'dark';

export type EmailAppearance = { theme: string; mode: EmailMode };

export type EmailPreview = { subject: string; html: string };

export const emailModes: { value: EmailMode; label: string }[] = [
    { value: 'auto', label: "Follow the reader's device" },
    { value: 'light', label: 'Always light' },
    { value: 'dark', label: 'Always dark' }
];

export const sampleMessages = [
    { value: 'email_verification', label: 'Confirm email address' },
    { value: 'sign_in_code', label: 'Sign-in code' },
    { value: 'password_reset', label: 'Password reset' },
    { value: 'team_invitation', label: 'Team invitation' },
    { value: 'item_shared', label: 'Shared item' },
    { value: 'ownership_offered', label: 'Ownership offer' },
    { value: 'test_message', label: 'Test email' }
] as const;

export type SampleMessage = (typeof sampleMessages)[number]['value'];

async function request<T>(path: string, method = 'GET', body?: unknown): Promise<T> {
    const res = await fetch(`/api/admin/email/${path}`, {
        method,
        headers: body === undefined ? undefined : { 'Content-Type': 'application/json' },
        body: body === undefined ? undefined : JSON.stringify(body)
    });
    if (!res.ok) throw new Error((await res.text()) || 'Request failed');
    return res.json();
}

export const fetchEmailAppearance = () => request<EmailAppearance>('appearance');
export const saveEmailAppearance = (appearance: EmailAppearance) => request<EmailAppearance>('appearance', 'PUT', appearance);
export const previewEmail = (appearance: EmailAppearance, message: SampleMessage) =>
    request<EmailPreview>('preview', 'POST', { ...appearance, message });
