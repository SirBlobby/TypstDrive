const COOKIE_NAME = 'typstdrive_sso_error';

export function takeSignInError(): string {
    if (typeof document === 'undefined') return '';
    const entry = document.cookie.split('; ').find((cookie) => cookie.startsWith(`${COOKIE_NAME}=`));
    if (!entry) return '';
    document.cookie = `${COOKIE_NAME}=; Path=/; Max-Age=0; SameSite=Lax`;
    try {
        return decodeURIComponent(entry.slice(COOKIE_NAME.length + 1));
    } catch {
        return '';
    }
}
