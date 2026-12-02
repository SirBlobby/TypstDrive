# Storage and history

**Site Settings → Content → Storage** shows how much space the whole server uses, and how much each account and team uses, largest first.

## Storage limits

- **Default quotas** set the most each person, and each team space, can store. Use `0` for no limit.
- **Usage by account** lets you search for someone and give them their own limit. Leave it empty to use the default.

When someone is full, new uploads are blocked. Nothing they already have is removed.

## Version history

**Document version history** sets how many versions each document keeps. When a document has more, the oldest ones are deleted. Lowering the number tidies every document straight away. Use `0` to keep every version.

**Project version history** has its own settings:

- **Automatic versions**: save a version when someone who changed a file leaves the project. When off, versions are only saved when people choose **Save Version** or press ++ctrl+s++.
- **Maximum versions per project**: the oldest versions are deleted when a project has more. Use `0` to keep every version.
- **Largest file in a version**: files bigger than this many MB, such as large images or PDFs, are left out of versions. Restoring a version leaves them as they are. Use `0` for no limit.

A project version stores every file, but a file that did not change between versions is stored only once. Version history does not count toward anyone's storage quota.

Automatic versions saved within 15 minutes of each other are already merged into one, so history does not fill up with tiny saves.

## Trash

**Trash** sets how many days deleted items are kept before they are removed for good. The default is 30 days, and the most is 365.

- Deleted documents, projects, folders and files wait in their owner's [trash](../guide/drive.md#trash), where they can be restored. They still count toward storage.
- Files imported with [Git sync](git.md) are ordinary project files and count toward storage. The rest of the repository does not.
- The server checks every hour and removes anything older than the limit. Lowering the limit applies to items already in the trash.
- With [object storage](../self-hosting/scaling.md#object-storage), files in the trash stay in the bucket until they are deleted for good, and are then removed within a few seconds.
- Use `0` to turn the trash off. Deleting then removes items straight away, and anything already in the trash is removed within the hour.

Changing the setting is recorded in the audit log.
