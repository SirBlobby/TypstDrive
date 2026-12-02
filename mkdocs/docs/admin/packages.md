# Packages

**Site Settings → Content → Packages** controls the server's [package library](../guide/packages.md).

| Setting | Default | What it does |
|---|---|---|
| Allow package publishing | On | When off, nobody but administrators can publish. Existing packages keep working. |
| Only administrators can publish | Off | Everyone can still use packages, but only administrators publish them. |
| Owners can delete their packages | On | When off, only administrators can delete packages. |
| Allow private packages | On | When off, new packages must be public. Packages that are already private stay private. |
| Default for new packages | Public | Used when the person publishing does not choose. |
| Maximum package size | No limit | Total size of one published version. `0` means no limit. |
| Maximum versions per package | No limit | Publishing stops at this many versions. `0` means no limit. |

Administrators can always publish and delete packages and see private ones, but size and version limits apply to them too. The same rules apply when someone publishes a team's project, and they look at the person publishing, not the team.

## Name spaces

Every person and team publishes under their own [name space](../guide/packages.md#your-name-space), such as `@ana/my-letter:0.1.0`. It comes from the username or team name and is fixed at the first publish. Packages from before name spaces keep their `@typstdrive` import and also get the new one.

Deleting an account or team deletes its packages and frees its name space, so someone else could later publish under the same name.

Packages with a `[template]` section are offered on the [New from template](../guide/templates.md) page to everyone who can use the package.

Only Typst projects can be published. [LaTeX projects](../guide/latex.md), whose entry point is a `.tex` file, cannot be published by anyone.
