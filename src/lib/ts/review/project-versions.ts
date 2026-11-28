import type { VersionSummary } from './versions';

export interface ProjectVersion extends VersionSummary {
    project_id: string;
    entrypoint: string;
}

export interface SnapshotFile {
    path: string;
    kind: 'text' | 'binary';
    size: number;
    content_hash: string;
    text: string | null;
}

async function errorText(res: Response, fallback: string) {
    return (await res.text()) || fallback;
}

export async function fetchProjectVersions(projectId: string): Promise<ProjectVersion[]> {
    const res = await fetch(`/api/projects/${projectId}/versions`);
    if (!res.ok) throw new Error(await errorText(res, 'Failed to load versions.'));
    return res.json();
}

export async function saveProjectVersion(projectId: string, label?: string): Promise<{ created: boolean; version: ProjectVersion | null }> {
    const res = await fetch(`/api/projects/${projectId}/versions`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ label: label ?? null })
    });
    if (!res.ok) throw new Error(await errorText(res, 'Failed to save the version.'));
    return res.json();
}

export async function renameProjectVersion(projectId: string, versionId: string, label: string) {
    const res = await fetch(`/api/projects/${projectId}/versions/${versionId}`, {
        method: 'PATCH',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ label })
    });
    if (!res.ok) throw new Error(await errorText(res, 'Failed to rename the version.'));
}

export async function restoreProjectVersion(projectId: string, versionId: string) {
    const res = await fetch(`/api/projects/${projectId}/versions/${versionId}/restore`, { method: 'POST' });
    if (!res.ok) throw new Error(await errorText(res, 'Failed to restore the version.'));
}

export async function fetchVersionFiles(projectId: string, versionId: string): Promise<SnapshotFile[]> {
    const res = await fetch(`/api/projects/${projectId}/versions/${versionId}/files`);
    if (!res.ok) throw new Error(await errorText(res, 'Failed to load the files of this version.'));
    return res.json();
}

export async function fetchCurrentFiles(projectId: string): Promise<SnapshotFile[]> {
    const res = await fetch(`/api/projects/${projectId}/current-files`);
    if (!res.ok) throw new Error(await errorText(res, 'Failed to load the current files.'));
    return res.json();
}
