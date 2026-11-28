type TabPreferences = {
	multipleTabs: boolean;
	maxTabs: number;
};

type SavedTabs = {
	tabs: string[];
	active: string;
};

function storageKey(projectId: string) {
	return `project-tabs:${projectId}`;
}

export function loadTabs(projectId: string): SavedTabs | null {
	try {
		const saved = JSON.parse(localStorage.getItem(storageKey(projectId)) ?? 'null');
		if (!saved || !Array.isArray(saved.tabs) || typeof saved.active !== 'string') return null;
		return { tabs: saved.tabs.filter((tab: unknown): tab is string => typeof tab === 'string'), active: saved.active };
	} catch {
		return null;
	}
}

export function saveTabs(projectId: string, tabs: string[], active: string) {
	try {
		localStorage.setItem(storageKey(projectId), JSON.stringify({ tabs, active }));
	} catch {
		return;
	}
}

export function tabAfterClosing(tabs: string[], closedId: string): string {
	const position = tabs.indexOf(closedId);
	const remaining = tabs.filter((tab) => tab !== closedId);
	return remaining[Math.min(position, remaining.length - 1)] ?? '';
}

export function tabsAfterOpening(tabs: string[], openedId: string, preferences: TabPreferences): string[] {
	if (!preferences.multipleTabs) return [openedId];
	const next = tabs.includes(openedId) ? tabs : [...tabs, openedId];
	if (preferences.maxTabs <= 0 || next.length <= preferences.maxTabs) return next;
	const others = next.filter((tab) => tab !== openedId);
	return [...others.slice(others.length - (preferences.maxTabs - 1)), openedId].sort((first, second) => next.indexOf(first) - next.indexOf(second));
}

export function sameTabs(first: string[], second: string[]) {
	return first.length === second.length && first.every((tab, index) => tab === second[index]);
}
