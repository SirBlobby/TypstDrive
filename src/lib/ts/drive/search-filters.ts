export type SearchFilterKey = 'doc' | 'type' | 'ext' | 'is' | 'tag' | 'role' | 'modified' | 'on' | 'before' | 'after' | 'larger' | 'smaller';

export interface SearchFilterValue {
    value: string;
    description: string;
}

export interface SearchFilterDefinition {
    key: SearchFilterKey;
    description: string;
    icon: string;
    hint: string;
    values?: SearchFilterValue[];
    isDate?: boolean;
    pattern?: RegExp;
    allowsSpaces?: boolean;
}

const EXTENSION_PATTERN = /^\.?[a-z0-9]+$/;
const SIZE_PATTERN = /^\d+(?:\.\d+)?(?:b|kb|mb|gb)$/;

export const searchFilters: SearchFilterDefinition[] = [
    { key: 'doc', description: 'Text inside documents', icon: 'mdi:text-search', hint: 'Type a phrase, then press Enter', allowsSpaces: true },
    {
        key: 'type',
        description: 'Kind of item',
        icon: 'mdi:shape-outline',
        hint: 'Pick a type',
        values: [
            { value: 'document', description: 'Any document' },
            { value: 'typst', description: 'Typst documents' },
            { value: 'latex', description: 'LaTeX documents' },
            { value: 'project', description: 'Projects' },
            { value: 'folder', description: 'Folders' },
            { value: 'file', description: 'Any uploaded file' },
            { value: 'image', description: 'Images' },
            { value: 'pdf', description: 'PDF files' },
            { value: 'font', description: 'Font files' },
            { value: 'other', description: 'Other uploaded files' }
        ]
    },
    { key: 'ext', description: 'File extension', icon: 'mdi:file-outline', hint: 'Such as png, csv or typ', pattern: EXTENSION_PATTERN },
    {
        key: 'is',
        description: 'Item state',
        icon: 'mdi:tag-outline',
        hint: 'Pick a state',
        values: [
            { value: 'starred', description: 'Starred documents and projects' },
            { value: 'shared', description: 'Shared with you' },
            { value: 'owned', description: 'Owned by you' },
            { value: 'public', description: 'Open to anyone with the link' }
        ]
    },
    { key: 'tag', description: 'Tagged with one of your tags', icon: 'mdi:tag-multiple-outline', hint: 'Pick a tag', allowsSpaces: true },
    {
        key: 'role',
        description: 'What you may do with a shared item',
        icon: 'mdi:account-key-outline',
        hint: 'Pick a role',
        values: [
            { value: 'editor', description: 'You can edit' },
            { value: 'suggester', description: 'You can suggest' },
            { value: 'viewer', description: 'You can only view' }
        ]
    },
    {
        key: 'modified',
        description: 'Modified recently',
        icon: 'mdi:clock-outline',
        hint: 'Pick a period',
        values: [
            { value: 'today', description: 'Today' },
            { value: 'week', description: 'The last 7 days' },
            { value: 'month', description: 'The last 30 days' },
            { value: 'year', description: 'The last 365 days' }
        ]
    },
    { key: 'on', description: 'Modified on a date', icon: 'mdi:calendar-outline', hint: 'YYYY-MM-DD', isDate: true },
    { key: 'before', description: 'Modified before a date', icon: 'mdi:calendar-arrow-left', hint: 'YYYY-MM-DD', isDate: true },
    { key: 'after', description: 'Modified after a date', icon: 'mdi:calendar-arrow-right', hint: 'YYYY-MM-DD', isDate: true },
    { key: 'larger', description: 'Larger than a size', icon: 'mdi:arrow-up', hint: 'Such as 500kb or 5mb', pattern: SIZE_PATTERN },
    { key: 'smaller', description: 'Smaller than a size', icon: 'mdi:arrow-down', hint: 'Such as 500kb or 5mb', pattern: SIZE_PATTERN }
];
