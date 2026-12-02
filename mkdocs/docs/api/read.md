# Read endpoints

Keys with the `read` scope can list and download the items owned by the key's account, or by a team when the `X-Workspace` header is sent. See [Team workspaces](index.md#team-workspaces). Items shared with you by other people are not included.

```http
Authorization: Bearer <api-key>
```

| Method | Endpoint | Returns |
|---|---|---|
| `GET` | `/v1/me` | Your account, the space the key is acting in, and the key itself. |
| `GET` | `/v1/storage` | Storage used and the quota of the space the key is acting in. |
| `GET` | `/v1/usage` | Your API requests today and your limits. |
| `GET` | `/v1/documents` | Every document, newest first. Add `?folder_id=` to list one folder. |
| `GET` | `/v1/documents/{id}` | One document with its Typst source. |
| `GET` | `/v1/documents/{id}/versions` | The document's version history, newest first. |
| `GET` | `/v1/documents/{id}/versions/{version_id}` | One version with its Typst source. |
| `GET` | `/v1/documents/{id}/comments` | Every comment and reply on the document. |
| `GET` | `/v1/documents/{id}/suggestions` | Every suggestion on the document, newest first. |
| `GET` | `/v1/projects` | Every project. |
| `GET` | `/v1/projects/{id}` | One project with its file list. |
| `GET` | `/v1/projects/{id}/files/{file_id}` | The raw contents of one project file. |
| `GET` | `/v1/folders` | Every folder with its parent and color. |
| `GET` | `/v1/files` | Every uploaded file. |
| `GET` | `/v1/files/{id}` | The raw contents of one uploaded file. |
| `GET` | `/v1/starred` | The documents and projects you starred. |
| `GET` | `/v1/teams` | The teams you belong to. |

## Account

`GET /v1/me`:

```json
{
  "id": "17fa...",
  "username": "alice",
  "space": { "kind": "personal", "id": "17fa...", "name": "alice", "role": "owner" },
  "key": { "name": "CI", "prefix": "td_1a2b", "scopes": ["read"], "expires_at": null }
}
```

`space` is the account the key is acting for. It is your own (`personal`) unless you send the `X-Workspace` header, in which case it is that team (`team`) and `role` is your role in it. `key` describes only the key used for the request. Your email address, administrator status and sign-in settings are never returned.

`GET /v1/storage` returns the storage of the same space:

```json
{
  "space_id": "17fa...",
  "documents_size_bytes": 120000,
  "files_size_bytes": 5400000,
  "projects_size_bytes": 830000,
  "total_size_bytes": 6350000,
  "quota_bytes": 1073741824
}
```

A `quota_bytes` of `0` means no limit.

`GET /v1/usage` returns your own API usage, across all your keys:

```json
{
  "requests_today": 42,
  "daily_quota": 0,
  "rate_limit_per_minute": 60,
  "key_count": 2,
  "max_keys": 10
}
```

`requests_today` includes this request. A `daily_quota` of `0` means no daily limit. `rate_limit_per_minute` is the limit for the key used, which is the lower of the key's own limit and your account's. Details of your other keys are not returned. See [Limits and caching](limits.md).

## Documents

```json
{
  "id": "4b8d...",
  "title": "Report",
  "folder_id": null,
  "created_at": "2026-01-01T10:00:00Z",
  "updated_at": "2026-01-02T08:30:00Z",
  "content": "= Report\n\nBody text."
}
```

The list returns the same fields without `content`. When the document is open in the editor, `content` is the live text, including changes that are not saved yet.

## Versions

```json
{
  "id": "e5a2...",
  "document_id": "4b8d...",
  "author": { "id": "17fa...", "name": "alice", "avatar_url": null },
  "editors": [],
  "content": "= Report\n\nEarlier body text.",
  "created_at": "2026-01-01T11:00:00Z",
  "updated_at": null,
  "kind": "manual",
  "label": "First draft"
}
```

`kind` is `manual`, `auto` or `restore`. The list returns the same fields without `content` and `document_id`.

## Comments and suggestions

Comments include `id`, `parent_id` (set on replies), `author`, `content`, `resolved`, `quoted_text` and timestamps. Suggestions include `id`, `author`, `original_text`, `replacement_text`, `note`, `status` (`pending`, `accepted`, `rejected` or `withdrawn`), `resolved_by` and timestamps.

## Projects

```json
{
  "id": "9c1e...",
  "name": "thesis",
  "entrypoint": "main.typ",
  "folder_id": null,
  "created_at": "2026-01-01T10:00:00Z",
  "updated_at": "2026-01-02T08:30:00Z",
  "files": [
    { "id": "a71f...", "path": "main.typ", "kind": "text", "mime_type": "text/plain" },
    { "id": "b02c...", "path": "figures/logo.png", "kind": "binary", "mime_type": "image/png" }
  ]
}
```

The list returns the same fields without `files`. Text files are downloaded as `text/plain; charset=utf-8`, binary files with their own content type.

## Folders and files

```json
{ "id": "f3d0...", "parent_id": null, "name": "Reports", "color": "#3b82f6", "created_at": "2026-01-01T10:00:00Z" }
```

```json
{
  "id": "c84b...",
  "name": "logo.png",
  "mime_type": "image/png",
  "folder_id": "f3d0...",
  "document_id": null,
  "size_bytes": 20481,
  "created_at": "2026-01-01T10:00:00Z",
  "updated_at": null
}
```

Images, PDFs, plain text, fonts, audio and video are downloaded with their own content type. Other types are sent as attachments.

## Starred items and teams

`/v1/starred` returns `{ "documents": [...], "projects": [...] }` using the same fields as the lists above. Starred items always belong to the key's own user, even when `X-Workspace` is sent.

```json
[{ "id": "2a90...", "name": "Design", "description": "Posters and slides", "icon": "mdi:palette-outline", "color": "#3b82f6", "default_role": "member", "namespace": "design", "role": "member", "member_count": 4, "created_at": "2026-01-01T10:00:00Z" }]
```

`description`, `icon`, `color` and `default_role` are `null` until the team sets them.

## Errors

| Status | Meaning |
|---|---|
| `401 Unauthorized` | Missing header, unknown key or expired key. |
| `403 Forbidden` | The key has no `read` scope, or API access is off for the account. |
| `404 Not Found` | The item does not exist or belongs to someone else. |
| `429 Too Many Requests` | Rate limit or daily quota reached. See [Limits and Caching](limits.md). |
