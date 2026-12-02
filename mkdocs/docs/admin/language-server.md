# Editor suggestions

**Site Settings → Content → Editor Suggestions** controls the language server ([tinymist](https://github.com/Myriad-Dreamin/tinymist)) behind suggestions while typing, hover help and go to definition in the Typst editor. A language server runs on this server for each open editor while its code is visible, so it uses memory and processor time. Error underlines in the editor come from the live preview, not from the language server, so they also show when suggestions are off.

| Setting | Default | What it does |
|---|---|---|
| Allow editor suggestions | On | When off, no language server is started. Editing, the preview, error underlines and the built-in snippets keep working. |
| Sessions for the whole server | `64` | How many editors can have suggestions at the same time. 1 to 1000. |
| Sessions for each person | `4` | How many of those one person can use at the same time. 1 to 50. |

When a limit is reached, newly opened editors work without suggestions until another editor closes. The defaults come from the `LSP_MAX_SESSIONS` and `LSP_MAX_SESSIONS_PER_USER` [environment variables](../self-hosting/configuration.md) until you save values here.

Changes apply to editors opened afterwards. Every change is recorded in the [audit log](security.md).
