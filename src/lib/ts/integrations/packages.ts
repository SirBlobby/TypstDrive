export interface Package {
    id: string;
    owner_id: string;
    namespace: string;
    name: string;
    description?: string;
    owner_name?: string;
    latest_version?: string;
    visibility: PackageVisibility;
    created_at: string;
}

export type PackageVisibility = 'public' | 'private';

export interface PackageVersion {
    id: string;
    version: string;
    entrypoint: string;
    created_at: string;
}

export interface PackagePolicy {
    publishing_enabled: boolean;
    admins_only: boolean;
    max_package_size_bytes: number;
    max_versions_per_package: number;
    allow_owner_delete: boolean;
    allow_private_packages: boolean;
    default_visibility: PackageVisibility;
}

export interface Publisher {
    account_id: string;
    handle: string;
    name: string;
    is_team: boolean;
}

export interface UserPackagePolicy extends PackagePolicy {
    handle: string;
    publisher_id: string;
    publishers: Publisher[];
    can_publish: boolean;
    can_delete_own: boolean;
    can_publish_private: boolean;
}

export interface PackageAccess {
    visibility: PackageVisibility;
    users: { id: string; username: string; email?: string }[];
    teams: { id: string; name: string }[];
}

async function accessRequest(packageId: string, path: string, method: string, body?: unknown): Promise<PackageAccess> {
    const res = await fetch(`/api/packages/${encodeURIComponent(packageId)}/access${path}`, {
        method,
        headers: body === undefined ? undefined : { 'Content-Type': 'application/json' },
        body: body === undefined ? undefined : JSON.stringify(body)
    });
    if (!res.ok) throw new Error((await res.text()) || 'Request failed');
    return res.json();
}

export const fetchPackageAccess = (packageId: string) => accessRequest(packageId, '', 'GET');
export const setPackageVisibility = (packageId: string, visibility: PackageVisibility) =>
    accessRequest(packageId, '/visibility', 'PUT', { visibility });
export const addPackageUser = (packageId: string, email: string) => accessRequest(packageId, '/users', 'POST', { email });
export const removePackageUser = (packageId: string, userId: string) => accessRequest(packageId, `/users/${userId}`, 'DELETE');
export const addPackageTeam = (packageId: string, teamId: string) => accessRequest(packageId, '/teams', 'POST', { team_id: teamId });
export const removePackageTeam = (packageId: string, teamId: string) => accessRequest(packageId, `/teams/${teamId}`, 'DELETE');

export async function fetchUserPackagePolicy(projectId?: string): Promise<UserPackagePolicy | null> {
    try {
        const query = projectId ? `?project_id=${encodeURIComponent(projectId)}` : '';
        const res = await fetch(`/api/packages/policy${query}`);
        return res.ok ? await res.json() : null;
    } catch {
        return null;
    }
}
