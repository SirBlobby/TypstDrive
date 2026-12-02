export const DEFAULT_TEAM_ICON = 'mdi:account-group-outline';

export const teamIconGroups: { label: string; icons: string[] }[] = [
    {
        label: 'Study and writing',
        icons: [
            DEFAULT_TEAM_ICON, 'mdi:school-outline', 'mdi:book-open-page-variant-outline', 'mdi:library-outline', 'mdi:notebook-outline',
            'mdi:pencil-outline', 'mdi:file-document-outline', 'mdi:newspaper-variant-outline'
        ]
    },
    {
        label: 'Science',
        icons: [
            'mdi:flask-outline', 'mdi:atom', 'mdi:microscope', 'mdi:dna', 'mdi:test-tube', 'mdi:telescope', 'mdi:brain', 'mdi:stethoscope',
            'mdi:heart-pulse', 'mdi:sigma', 'mdi:function-variant', 'mdi:calculator-variant-outline'
        ]
    },
    {
        label: 'Technology',
        icons: [
            'mdi:code-tags', 'mdi:laptop', 'mdi:server-outline', 'mdi:robot-outline', 'mdi:chip', 'mdi:database-outline', 'mdi:console',
            'mdi:cube-outline', 'mdi:rocket-launch-outline', 'mdi:hammer-wrench', 'mdi:cog-outline', 'mdi:puzzle-outline'
        ]
    },
    {
        label: 'Work',
        icons: [
            'mdi:briefcase-outline', 'mdi:domain', 'mdi:bank-outline', 'mdi:scale-balance', 'mdi:gavel', 'mdi:handshake-outline',
            'mdi:bullhorn-outline', 'mdi:lightbulb-on-outline', 'mdi:chart-line', 'mdi:chart-bar', 'mdi:shield-outline', 'mdi:lock-outline'
        ]
    },
    {
        label: 'Art and sport',
        icons: [
            'mdi:palette-outline', 'mdi:brush', 'mdi:camera-outline', 'mdi:movie-open-outline', 'mdi:music', 'mdi:microphone-outline',
            'mdi:drama-masks', 'mdi:gamepad-variant-outline', 'mdi:soccer', 'mdi:basketball', 'mdi:trophy-outline'
        ]
    },
    {
        label: 'Nature and places',
        icons: [
            'mdi:leaf', 'mdi:tree-outline', 'mdi:earth', 'mdi:white-balance-sunny', 'mdi:weather-night', 'mdi:fire', 'mdi:water-outline',
            'mdi:paw-outline', 'mdi:cat', 'mdi:dog', 'mdi:airplane', 'mdi:train', 'mdi:car-outline', 'mdi:compass-outline', 'mdi:map-outline'
        ]
    },
    {
        label: 'Other',
        icons: ['mdi:star-outline', 'mdi:heart-outline', 'mdi:flag-outline', 'mdi:home-outline', 'mdi:coffee-outline', 'mdi:food-outline']
    }
];

const knownIcons = new Set(teamIconGroups.flatMap((group) => group.icons));

export function teamIcon(icon: string | null | undefined) {
    return icon && knownIcons.has(icon) ? icon : DEFAULT_TEAM_ICON;
}

export function iconLabel(icon: string) {
    return icon.replace('mdi:', '').replace(/-(outline|variant)/g, '').replaceAll('-', ' ');
}

export function matchingIconGroups(query: string) {
    const wanted = query.trim().toLowerCase();
    return teamIconGroups
        .map((group) => ({
            label: group.label,
            icons: group.icons.filter((icon) => group.label.toLowerCase().includes(wanted) || iconLabel(icon).includes(wanted))
        }))
        .filter((group) => group.icons.length > 0);
}
