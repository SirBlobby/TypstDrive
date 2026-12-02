## Before you update

- Back up first. The database is upgraded to version 28 when the server starts.
- Packages are now imported as `@username/name:version`. Imports that start with `@typstdrive` keep working for packages published before this release.
- The `/api/packages/{name}` addresses used by the web app now take the package's ID instead of its name.
- The live preview uses a WebSocket. A reverse proxy that already passes live editing through needs no change.

## Updates

- Replaced preview requests with a live preview over WebSockets that sends only the pages that changed (7db1967)
- Moved the error bar below the preview, full width, with the code, line and hints for every error (0a84ae5)
- Redesigned team settings with sections, role icons and an overview of storage and content (21dbf5a)
- Gave every person and team their own lowercase package name space, fixed at their first publish (0adb49e)
- Made usernames unique regardless of capital letters, and reserved `preview`, `local`, `typstdrive` and `template` (0adb49e)
- Rebuilt all emails on one design that follows a theme in light and dark mode (5709d23)
- Logged object storage listing failures that were silent before (c4714fb)
- Removed the preview update delay setting, which the live preview no longer needs (7db1967)
- Updated web packages and the documentation (bc36233, df23321)

## Additions

- Git sync over SSH with a key for each person and confirmed server keys (#45) (2a5a02b)
- Typing straight into the pages in preview-only mode (7db1967)
- Projects from ZIP archives, and dragging files and folders in the file tree (265faa5)
- Templates published on the server in New from template, with a filter and a TypstDrive tag (#46) (5145a4a)
- Search filters for type, extension, state, role, date and size (c719ae2)
- Team icons, colors, descriptions and a default role for new members (21dbf5a)
- Email theme setting with a preview of every email (5709d23)
- Admin settings for live preview and ZIP import limits (7db1967, 265faa5)
- Editor settings for typing in the preview and the error bar (7db1967)
- `PREVIEW_MAX_CONNECTIONS_PER_USER` and `PREVIEW_MAX_CONNECTIONS_PER_ADDRESS` (7db1967)

## Fixes

- Fixed permanently deleted and replaced files staying in the S3 bucket (c4714fb)
- Removed leftover Git caches, ownership offers and previews of deleted items (c4714fb)
- Fixed publishing packages from a team's project (0adb49e)
- Fixed packages being published incomplete when saving a file failed (0adb49e)
- Fixed Git over SSH in team spaces (ffc48e2)
- Ended live connections when someone signs out or loses access (eb5d262)
- Expired desktop devices after 90 days without use, hid version history from viewers, and stopped `OIDC_<NAME>_TRUST_EMAIL` from matching existing accounts (acb0200)
- Blocked private IPv4 addresses written as IPv6, and images from other websites in Markdown previews (eb5d262, acb0200)

## Thanks

Thanks to @oskardotglobal for Git over SSH and the server templates idea, and to @h4ckua11 for the ZIP import and live preview work in #44.

**Full Changelog**: https://github.com/SirBlobby/TypstDrive/compare/2.3.2...2.3.3
