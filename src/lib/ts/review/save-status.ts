export type SaveStatus = 'idle' | 'saving' | 'saved' | 'unchanged' | 'error';

export const SAVE_STATUS_VISIBLE_MS = 2500;

export const saveStatusLabels: Record<SaveStatus, string> = {
	idle: '',
	saving: 'Saving...',
	saved: 'Version saved',
	unchanged: 'No changes',
	error: 'Save failed'
};

export const saveStatusIcons: Record<SaveStatus, string> = {
	idle: '',
	saving: 'mdi:loading',
	saved: 'mdi:check',
	unchanged: 'mdi:check',
	error: 'mdi:alert-circle-outline'
};
