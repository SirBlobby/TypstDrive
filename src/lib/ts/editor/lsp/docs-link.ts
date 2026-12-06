/** A short muted label for the hover tooltip's docs footer, such as "Typst reference · Model". */
export function docsSectionLabel(href: string): string {
    let url: URL;
    try {
        url = new URL(href);
    } catch {
        return 'Documentation';
    }
    const match = url.hostname === 'typst.app' ? /^\/docs\/reference\/([a-z0-9-]+)(?:\/|$)/.exec(url.pathname) : null;
    if (!match) return 'Documentation';
    const section = match[1].replace(/-/g, ' ');
    return `Typst reference · ${section.charAt(0).toUpperCase()}${section.slice(1)}`;
}
