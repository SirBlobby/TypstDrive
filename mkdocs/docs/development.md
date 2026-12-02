# Developing TypstDrive

## Contributing

Contributions are welcome, whether that is a bug fix, a new feature or an improvement to the documentation. Questions are welcome on the [TypstDrive Discord](https://discord.gg/gRsKdTYj7A).

### Workflow

1. Open an [issue](https://github.com/SirBlobby/TypstDrive/issues) first for anything larger than a small fix, so the approach can be agreed before you write code.
2. Fork the repository and create a branch from `dev`.
3. Make your change, keeping each pull request focused on one thing.
4. Run the checks below and make sure they pass.
5. Open a pull request against `dev` and fill in the template. Describe what changed, why, and how you tested it. Add screenshots for interface changes.
6. A maintainer reviews it. Pull requests need one approval, resolved review threads and passing checks before they can be merged.

### Code style

- Use clear, descriptive names for variables and functions. Avoid abbreviations.
- Let names and small functions explain what the code does, and use comments for what the code cannot say. See [Comments](#comments).
- Do not use emojis in code or documentation.
- Write each commit message as one short subject line, with no description.
- Keep files short and grouped by feature. Split a file when it grows past a few hundred lines.
- In the web app, import shared code with `#lib/...`, which `package.json` maps to `src/lib` through `imports`:
    - `#lib/ts/folder/name` points to `src/lib/ts/folder/name.ts`, so leave off the `.ts`. For a `.svelte.ts` file write `#lib/ts/folder/name.svelte`.
    - `src/lib/ts` is grouped by feature: `account`, `collab` (live editing and presence), `drive`, `editor` (with `keybinds`, `lsp`, `minimap` and `slash`), `integrations` (Git, citations, packages), `preview` (compiling and the preview), `review` (comments, suggestions and versions), `sharing`, `site`, `themes` and `ui`. Shared stores stay in `store.ts`. Put new code in the folder of the feature it belongs to.
    - `#lib/components/Name.svelte` points to the component file, so keep the `.svelte`.
    - TypeScript does not add file extensions to `imports` targets on its own, which is why the `ts` folder has its own entry with `.ts` at the end. A new folder under `src/lib` needs its own entry in the same way.
- On the server, return errors instead of panicking. Do not use `unwrap` or `expect` on values that come from requests, the database or the network.
- On the server, group files that belong together in a module folder instead of giving them a shared prefix, such as `drive/projects/versions/` rather than `drive/project_versions.rs`. Keep a module's shared helpers in its `mod.rs` and its request handlers in their own files.

### Comments

Comments are welcome when they tell the next reader something the code cannot. Before adding one, try a clearer name or a small function first. If the comment is still useful, keep it short and keep it next to the code it is about.

Good reasons for a comment:

- **Why** the code is written this way when it is not obvious, such as the order of two steps that must not be swapped.
- A **workaround** for a bug or limit in another tool, browser or library, ideally with a link to the issue.
- A **rule the code relies on** that is enforced somewhere else, such as "callers have already checked access".
- **Security** reasons, such as why a value is escaped, sanitized or compared in constant time.
- A **reference** to a specification, protocol or file format the code follows.
- **Doc comments** on public functions and types: Rust `///` and `//!`, and `/** */` in TypeScript. Describe what the item is for and anything a caller must know, not how it works line by line.
- **`TODO` notes** that say what is missing and why it is not done yet. Open an issue for anything bigger and link it.

Leave these out:

- Comments that repeat the code, such as `// increment the counter` above `count += 1`, or `// returns the user` above `fn get_user`.
- Labels for obvious sections, such as `// imports` or `// handlers`.
- Commented-out code. Delete it; Git keeps the history.
- Change notes, author names or dates. These belong in commit messages and pull requests.
- Step-by-step narration of what each line does, which AI tools often add. Remove it before opening a pull request.
- Emojis.

```rust
// Bad: says what the code already says.
// Save the content to the database.
save_content(&state, &target, &content).await;

// Good: explains a choice the code cannot show.
// Compare the whole encoded document, not the state vector:
// deleting text does not change the state vector.
let content = encoded_content(&awareness).await;
```

Reviewers may ask you to remove comments that add nothing, or to add one where a reader would be left guessing.

### Checks

Every pull request runs the same checks in CI. Run them locally first:

```bash
bun run check
bun run build
cargo test --manifest-path server/Cargo.toml
cargo clippy --manifest-path server/Cargo.toml -- -D warnings
python3 .github/scripts/check_emojis.py dev
```

The last command checks your branch against `origin/dev` for added emojis.

### Documentation

Update the pages in `mkdocs/docs/` in the same pull request when you change behavior, settings, the API or the interface. New settings belong in the [Settings reference](self-hosting/configuration.md), and new API endpoints in the [API section](api/index.md).

### Reporting bugs

Open an issue with the TypstDrive version, how it is installed, the database in use, the steps to reproduce the problem, and what you expected to happen. Include relevant server logs with personal details removed.

## Running locally

Clone the Typst compiler into `typst/` first, at the commit pinned in the `Dockerfile`:

```bash
git clone https://github.com/typst/typst.git typst
git -C typst checkout <commit from the Dockerfile>
```

### Web app

```bash
bun install
bun run dev
```

The development server proxies `/api`, `/pdf` and `/yjs` to the Rust server on `localhost:3000`.

### Server

1. Install system dependencies, for example `sudo apt-get install pkg-config libssl-dev lld` on Ubuntu. The server links with `lld` on Linux, set in `server/.cargo/config.toml`.
2. Install [tinymist](https://github.com/Myriad-Dreamin/tinymist) and make sure it is on your `PATH`. The server uses it for language server features.
3. Install `git` and make sure it is on your `PATH`. The server uses it for [Git sync](guide/git.md) with servers other than GitHub and GitLab.
4. Export the environment variables from [Settings reference](self-hosting/configuration.md).
5. Run the server:

    ```bash
    cd server
    cargo run
    ```

## Documentation

The documentation is built with [Material for MkDocs](https://squidfunk.github.io/mkdocs-material/).

```bash
pip install -r mkdocs/requirements.txt
bun run docs
```

`bun run docs` serves the site with live reload. `bun run docs:build` builds it into `mkdocs/site` and fails on broken links.

## Continuous integration

| Workflow | Trigger | Purpose |
|---|---|---|
| `ci.yml` | Pushes to `main` or `dev`, pull requests | Type checks and builds the web app, then checks, tests and lints the server. |
| `code-rules.yml` | Pull requests | Fails when the changes add emojis. |
| `docker-publish.yml` | Pushes to `main`, `v*` tags, releases | Builds the Docker image and pushes it to `ghcr.io`. |
| `docs.yml` | Pushes to `main` that change `mkdocs/` | Builds this site and publishes it to GitHub Pages. |

The image workflow signs in to `ghcr.io` with the built-in `GITHUB_TOKEN`. Run it manually with `linux/amd64,linux/arm64` to build arm images too.

Workflows on pull requests from forks wait for a maintainer to approve them before they run.

### Branch rules

`main` and `dev` are protected:

- Changes go through a pull request with one approval and resolved review threads.
- The `frontend`, `backend` and `code-rules` checks must pass.
- Force pushes and deleting the branch are blocked.
- Merged branches are deleted automatically.

Repository admins can bypass these rules.

## Writing queries

Write SQL with numbered placeholders (`$1`, `$2`, ...) and wrap every query string in `sql(...)`, or `sql_owned(...)` for one built with `format!`, both from `crate::db`. On MySQL these rewrite the placeholders to `?`, `CAST(... AS BIGINT)` to `SIGNED` and `ON CONFLICT` to `ON DUPLICATE KEY UPDATE`.

- Number placeholders in order and use each one once. Bind a value twice if it is needed twice.
- Do not use `RETURNING`. Run the write, then select the row.
- Add indexes to `INDEXES` in `db/schema/mod.rs`. On MySQL, only index columns that are keys, references, unique or have a default, because other `TEXT` columns become `LONGTEXT`, which cannot be indexed.
- Select only the columns you need. Avoid loading document content or file data in list queries.

## Database changes

Tables are declared in `server/src/db/schema/`. Raise `CURRENT_VERSION` in `db/migrate.rs` when you add a table or column, or existing databases will not get it.

## Stored files

Several rows in `files` can share one object in the bucket. Never delete an object directly. Collect the keys with `stored_keys` before the rows are deleted or replaced, then pass them to `remove_unused`, both in `file_storage/cleanup.rs`. It only removes objects no row uses any more.

## Emails

Email templates are in `server/src/email/templates/`, one `.html` and one `.txt` file each. Use the `{{color_...}}` values from `email/palette.rs` instead of fixed colors, together with the matching `email-...` class so dark mode works. Add new emails to `email/samples.rs` so they show in the preview.

The built-in themes are listed in both `src/lib/ts/themes/builtin-palettes.ts` and `server/src/email/palette.rs`. Change both together.

## Caches

The server keeps a few things in memory so common requests do not reach the database:

| What | Where | How it is refreshed |
|---|---|---|
| Site settings | `admin/site_settings.rs` | Cleared by `save_settings`, on other copies through Redis, and reloaded at least once a minute. Always write settings through `save_settings`. |
| Site and personal themes | `themes/cache.rs` | Reloaded when a theme changes, on other copies through Redis. |
| Typst Universe template list | `templates/index.rs` | Refreshed from Typst Universe every six hours. Templates published on the server are read from the database each time. |
| Typst standard library and system font list | `compile/world.rs`, `compile/fonts.rs` | Built once at the first compile and shared by every compile after it. Documents with their own fonts get their own font list. |
