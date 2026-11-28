import type { SnapshotFile } from './project-versions';

export type FileChangeStatus = 'added' | 'removed' | 'modified' | 'unchanged';

export interface FileChange {
    path: string;
    status: FileChangeStatus;
    before: SnapshotFile | null;
    after: SnapshotFile | null;
}

function changeStatus(before: SnapshotFile | null, after: SnapshotFile | null): FileChangeStatus {
    if (!before) return 'added';
    if (!after) return 'removed';
    return before.content_hash === after.content_hash ? 'unchanged' : 'modified';
}

export function compareSnapshots(beforeFiles: SnapshotFile[], afterFiles: SnapshotFile[]): FileChange[] {
    const beforeByPath = new Map(beforeFiles.map((file) => [file.path, file]));
    const afterByPath = new Map(afterFiles.map((file) => [file.path, file]));
    const paths = [...new Set([...beforeByPath.keys(), ...afterByPath.keys()])].sort((first, second) => first.localeCompare(second));
    return paths.map((path) => {
        const before = beforeByPath.get(path) ?? null;
        const after = afterByPath.get(path) ?? null;
        return { path, status: changeStatus(before, after), before, after };
    });
}

export function isTextChange(change: FileChange) {
    return (change.before?.text ?? null) !== null || (change.after?.text ?? null) !== null;
}

export function formatSize(bytes: number) {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}
