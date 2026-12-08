import { writable } from 'svelte/store';

export const PROJECT_URL = 'https://github.com/SirBlobby/Typserif';
const DEFAULT_LOGO_URL = '/favicon.png';
const PLAIN_MARK_URLS: Record<LogoVariant, string> = { light: '/logo-mark-dark.svg', dark: '/logo-mark-light.svg' };

export type BrandingSettings = {
    site_name: string;
    tagline: string;
    accent_color: string;
    login_message: string;
    logo_background: boolean;
};

export type LogoVariant = 'light' | 'dark';

export type Branding = BrandingSettings & {
    logo_updated_at: string | null;
    dark_logo_updated_at: string | null;
    customized: boolean;
};

export const defaultBranding: Branding = {
    site_name: 'Typserif',
    tagline: 'A collaborative Typst editor and document manager.',
    accent_color: '',
    login_message: '',
    logo_background: false,
    logo_updated_at: null,
    dark_logo_updated_at: null,
    customized: false
};

export const brandingStore = writable<Branding>(defaultBranding);

export function toSettings(branding: Branding): BrandingSettings {
    return {
        site_name: branding.site_name,
        tagline: branding.tagline,
        accent_color: branding.accent_color,
        login_message: branding.login_message,
        logo_background: branding.logo_background
    };
}

export function uploadedLogoAt(branding: Branding, variant: LogoVariant): string | null {
    return variant === 'dark' ? branding.dark_logo_updated_at : branding.logo_updated_at;
}

function variantUrl(variant: LogoVariant, updatedAt: string) {
    const version = `v=${encodeURIComponent(updatedAt)}`;
    return variant === 'dark' ? `/api/branding/logo?variant=dark&${version}` : `/api/branding/logo?${version}`;
}

export function logoUrl(branding: Branding, variant: LogoVariant = 'light') {
    const darkUpdatedAt = variant === 'dark' ? branding.dark_logo_updated_at : null;
    if (darkUpdatedAt) return variantUrl('dark', darkUpdatedAt);
    if (branding.logo_updated_at) return variantUrl('light', branding.logo_updated_at);
    return PLAIN_MARK_URLS[branding.logo_background ? 'dark' : variant];
}

export function faviconUrl(branding: Branding) {
    return branding.logo_updated_at ? variantUrl('light', branding.logo_updated_at) : DEFAULT_LOGO_URL;
}

export async function loadBranding() {
    try {
        const res = await fetch('/api/branding');
        if (res.ok) brandingStore.set(await res.json());
    } catch {
        brandingStore.set(defaultBranding);
    }
}

export function applyAccentColor(color: string) {
    const root = document.documentElement;
    if (color) {
        root.style.setProperty('--color-accent', color);
        root.style.setProperty('--color-accent-soft', `color-mix(in srgb, ${color} 18%, var(--color-surface))`);
    } else {
        root.style.removeProperty('--color-accent');
        root.style.removeProperty('--color-accent-soft');
    }
}
