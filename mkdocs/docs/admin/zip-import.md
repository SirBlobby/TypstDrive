# ZIP import

**Site Settings → Content → ZIP Import** controls [creating projects from a `.zip` archive](../guide/projects.md#importing-a-project-from-a-zip-archive) and unpacking `.zip` files uploaded into a project.

| Setting | Default | What it does |
|---|---|---|
| Allow ZIP import | On | When off, **From ZIP** is not offered in the drive, the server refuses archives, and `.zip` files uploaded into a project are stored as they are. |
| Files in an archive | `1000` | The most files one archive can hold. 1 to 10000. |
| Largest file (MB) | `50` | The unpacked size of one file. 1 to 2000. |
| Unpacked size (MB) | `200` | All files together. 1 to 2000. |

Archives are unpacked in memory, so a high limit needs enough of it. The upload itself is limited by `UPLOAD_MAX_MB`, and imported files count toward the owner's storage limit. Every change is recorded in the [audit log](security.md).
