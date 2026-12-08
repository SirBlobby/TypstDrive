# Typserif Desktop

[Typserif Desktop](https://github.com/SirBlobby/typserif-desktop) is a companion app for Linux, Windows and macOS that keeps your documents as ordinary files on your computer and syncs them with Typserif.

## What it does

- Write Typst offline, with a live preview and the same kind of editor as the web app.
- Write basic LaTeX in `.tex` files and projects too, with a LaTeX toolbar. The app previews LaTeX with a simpler converter. For packages, `\input` and bibliographies, download Tectonic in the app's **Settings → System**, and only open LaTeX files you trust. See [LaTeX documents](latex.md).
- Add references by DOI, arXiv, PubMed, PMC or Semantic Scholar ID and sync Zotero into bibliography files, like the web editor's [citation tools](citations.md). Connect Zotero in the app's own **Settings → Citations**.
- Show the editor and preview side by side, the editor only, or the preview only.
- Write on the page itself in preview only: select and format text, use `/` commands, and edit simple tables and images, like the web editor.
- Find files with `Ctrl+P`, search a whole project with `Ctrl+Shift+F`, and see every shortcut with `F1`.
- Drop files on a project folder to add them. `.zip` files are unpacked there, and existing files are kept.
- Work with project files and folders like the web editor: create files from the same **New file** window, make folders, and rename or delete folders with everything inside them.
- Browse your Typserif folders, documents and projects, including things shared with you.
- Preview cloud documents and projects live without downloading them.
- Download the ones you want onto your computer and keep them in sync.
- Edit together with others live when you are online, with comments, suggestions and version history. Projects get comments and suggestions too.
- Resolve conflicts when the same file changed in two places.
- Share cloud items, star them, restore them from the trash, and search inside cloud documents.
- Use templates and packages published on your server, and publish a cloud project as a package.
- Keep the app in the tray and start it when you sign in, in **Settings → System**.
- Write a quick note from anywhere with `Ctrl+Alt+N` (`Cmd+Option+N` on a Mac) or **Quick note** in the tray menu. Notes are saved in a **Quick notes** folder in your workspace and, when you are signed in, can be added to your cloud drive too. Turn the shortcut off in **Settings → System**.
- Move between pages and zoom the preview with **Fit width**, **Fit page** or a set size from the zoom menu above it.
- Use Vim or Emacs keys, and turn off the `/` command list, in **Settings → Editor**.
- Paste an image into a Typst or LaTeX file: it is saved next to the file and inserted for you.
- **Edit table** (in the insert menu or `/edit table`) opens the table at the cursor in a grid, as in the web editor.
- Turn on **Word goals and focus mode**, **Format on save** and, when your server has a grammar checker, **Check grammar and style** in **Settings → Editor**.
- When you are signed in: your snippets and your teams' snippets show in `/` and autocomplete, the bell in the top bar shows your notifications, and comments support `@` mentions, **Assign** and a **Mine** tab. In the cloud view you can tag items (**Tags** in an item's menu, `tag:` in search), and **Continue where you left off** shows what you opened last here or in the browser.
- Keep working offline: downloaded cloud documents and projects are saved on your computer and sync when you are back online, merging changes made elsewhere.
- Use the custom themes you made in Typserif, in **Settings → Appearance**.
- Folder colors you choose in Typserif show in the app, and the other way around.

## Connecting the app

1. In Typserif Desktop, open **Settings** and enter the address of your Typserif server.
2. Choose **Sign in**. Your browser opens Typserif.
3. Sign in as usual. Typserif shows a one-time key.
4. Paste the key into the app.

The app now shows your account picture and your Typserif files.

## Managing devices

Every connected app is listed in **Settings → Devices** in Typserif, with whether it is online. Revoke a device to sign it out straight away, for example if a laptop is lost.

## Installing

Download a package for Windows, macOS, Debian, Ubuntu, Fedora or Arch, or an AppImage, from the [Typserif Desktop releases](https://github.com/SirBlobby/typserif-desktop/releases).

Typserif Desktop is also a community project and is not affiliated with the official Typst project.
