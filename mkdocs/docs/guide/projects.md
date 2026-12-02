# Projects

A project is a document made of many files. Use one when a single file is no longer enough: a book with a file per chapter, a thesis with a bibliography, or a template you want to reuse.

## Creating a project

Choose **New → Project** in the drive and pick a **Language**. The project is created in the folder you are looking at.

- A **Typst** project starts with a `main.typ` file and a `typst.toml` file that describes it.
- A **LaTeX** project starts with a single `main.tex` file. Other files are pulled in with `\input`, `\include`, `\includegraphics` or a bibliography, as usual; see [LaTeX documents](latex.md).

## Importing a project from a ZIP archive

Choose **New → From ZIP** in the drive and pick a `.zip` file, for example a repository downloaded from GitHub. Every file in the archive is added to a new project in the folder you are looking at.

- If one folder holds every file, as in GitHub downloads, that folder is removed so the files land at the top of the project.
- Hidden files and folders, such as `.git` or `.DS_Store`, and the `__MACOSX` folder are skipped.
- The entry point is the one named in `typst.toml`, otherwise `main.typ` or `main.tex`, otherwise the Typst or LaTeX file closest to the top.
- An archive can hold up to 1000 files, 50 MB per file and 200 MB unpacked, unless your administrator chose other limits or turned ZIP import off. The upload itself is limited like any other upload, and the files count toward your storage.

## Working in a project

The project editor looks like the document editor, with a file list on the left. Folders show as a tree you can open and close.

- **New file** opens a window where you pick a type (Typst, LaTeX, Bibliography, Markdown or Text), a name and a folder. Typing your own extension, such as `data.csv`, overrides the type.
- **New folder** makes an empty folder. **Upload file** adds files from your computer. A `.zip` file is unpacked, keeping its folders and skipping hidden files, within the same limits as [importing a ZIP archive](#importing-a-project-from-a-zip-archive). If your administrator turned ZIP import off, the `.zip` file is added as it is. When you have clicked a folder in the file list, uploads go into that folder; click a file or the empty space below the list to upload to the top of the project again. Files with the same path are replaced.
- Hover over a folder to add a file or folder inside it, **rename** it or **delete** it. Renaming a folder moves everything inside it. Deleting a folder removes every file inside it.
- Hover over a file to rename or delete it. Renaming accepts a new path, so it can also move the file to another folder. Press ++enter++ to rename or ++escape++ to cancel.
- Drag a file or folder onto another folder to move it there. Drop it on **Move to top level** to move it out of every folder. Dropping files from your computer onto a folder uploads them into that folder.
- Click an image or PDF to preview it in place of the editor, with zoom, download and open-in-new-tab buttons. Other uploaded files, such as fonts, offer a download instead. Click a text file, or the close button, to go back to editing.
- The toolbar matches the open file: Typst and LaTeX files get their formatting buttons, Markdown files get headings, bold, italic, strikethrough, links, lists, task lists, quotes, code blocks, tables and images, and bibliography, data and text files get comments, find and replace.
- While a Markdown file (`.md`) is open, the preview shows it rendered as you type, in place of the compiled project. Images with a path relative to the file, such as `![Figure](figures/plot.png)`, show the project's own files. Images from other websites are not loaded, so opening a shared file never contacts another server. Switch to a `.typ` or `.tex` file to see the compiled project again.
- Every text file you open gets a tab above the editor. Click a tab to switch back to that file, with your cursor and scroll position where you left them. Drag a tab to move it. Close a tab with its close button or a middle click. Your open tabs are remembered in your browser for each project.
- Choose which file is the **entry point**, the file that is rendered, with the star next to it. It is `main.typ`, or `main.tex` in a LaTeX project, unless you change it. Any `.typ` or `.tex` file can be the entry point, and the owner and editors can change it. Renaming or moving the entry point, or its folder, keeps it as the entry point. If it is deleted, `main.typ` or `main.tex` takes its place, or else the `.typ` or `.tex` file nearest the top of the project.
- Files can include each other, for example `#include "chapters/intro.typ"`.
- Bibliographies (`.bib`), data files and images live right next to your text. **Edit → Citations** adds references by DOI, arXiv, PubMed or Semantic Scholar ID and syncs Zotero into them; see [Citations](citations.md).
- **New → From Git** in your drive creates a project from a Git repository, and **File → Git Sync** links an existing project to a folder in a Git repository so you can pull and push changes; see [Git sync](git.md).
- The owner can also use images and files from their drive. People the project is shared with only get the owner's fonts, so upload images into the project itself if others need to see them. The **Insert image** button in the formatting bar does this for you: it searches the project and your drive, and copies a drive image into the project when you pick it.
- Everyone working on the project sees each other's changes live in every text file. Small profile pictures next to a file show who has it open, and a collapsed folder shows everyone inside it. Click a picture at the top of the editor to [follow](collaboration.md#following-someone) that person.
- Collapse the file list when you want more room.

The project editor has the same formatting tools, page settings, preview, view modes, presentation mode and export options as the document editor. The toolbar follows the open file: `.tex` files get the LaTeX toolbar, and **Page settings** is hidden for them.

## Switching files and running commands

Press **Cmd+P** on macOS or **Ctrl+P** on Windows/Linux to open the file switcher. Type part of a filename to filter the list, use the arrow keys to choose a file, and press Enter to open it. Escape closes the switcher. While it is open, typing goes into its search field and the editor behind it stays inactive.

The switcher includes all project files: text, images, PDFs, fonts and other assets. Selecting an image or PDF opens its preview; other assets offer a download. Open editor tabs appear first when the search is empty.

The switcher appears near the top of the window without dimming or blurring the editor. Compact, single-line results show filenames alongside their folders, or commands alongside their descriptions. Its results area grows with the visible results up to a maximum height, then scrolls for longer lists, and fits within shorter windows. Empty results stay compact.

Type **/** at the start of the file switcher's input to show the same commands as the editor's slash palette. For example, **/bold** filters to Bold. Use the arrow keys to choose a command and press Enter to run it at the editor's current selection. Delete the leading slash to return to searching files. Typing **/** directly in the editor also opens its slash command palette.

## Document outline

The **Outline** panel below the file tree lists headings in the active Typst, Markdown, or LaTeX file. Heading-level badges show the hierarchy. Click a heading to jump to it in the editor.

Drag the panel's top edge to resize it, or use its chevron to collapse and expand it. The outline updates as the file changes.

## Find in Files

Choose **Find in Files** from the editor's slash commands, choose **File > Find in Files**, or press **Cmd+Shift+F** on macOS or **Ctrl+Shift+F** on Windows/Linux to search all project text files. A floating search palette opens near the top of the window, including when the file tree is collapsed. The editor stays visible without dimming or blur, and typing stays inside the search field.

Type at least two characters to show compact matches grouped by file, with their line numbers. The palette grows with its results up to a maximum height, then scrolls; an empty search stays compact. Use the arrow keys and Enter, or click a result, to close the palette, open its file, jump to the match, and highlight the search term in the editor. Press Escape, click outside the palette, or use its close button to dismiss it.

## Version history

A project version is a snapshot of every file in the project, including images, and which file is the main file.

Only people who can edit see the version history. Viewers and public links never see older versions, so text you removed stays hidden from them.

- A version is saved when someone who changed a file leaves the project, and when you choose **File → Save Version** or press ++ctrl+s++.
- Nothing is saved if nothing changed. Automatic saves within 15 minutes of each other are merged into one.
- Your administrator can turn automatic versions off, limit how many versions a project keeps, and leave very large files out of versions. See [Storage and history](../admin/storage.md#version-history).
- Open **File → Version History** to see each version. The file list shows which files were added, removed or changed. Select a file to see its changes, or compare the version with the project as it is now.
- Owners and editors can name a version and restore it. Restoring puts every file back the way it was, removes files added since, and brings back files deleted since. The project is saved as a version first, so you can undo a restore from history.

## Downloading a project

Choose **File → Download Project**, or the download button on the project in your drive. The ZIP file contains every project file. When you own the project, it also includes any of your uploaded images and fonts the project uses, so it works on its own anywhere Typst runs.

!!! tip
    If you compile the downloaded project with the Typst command-line tool, add `--font-path .` so it finds the included fonts.

## Sharing a project

Share a project like a document, from the **Share** button. See [Sharing](sharing.md).

## Turning a project into a package

A finished template or set of functions can be published as a [package](packages.md) so others on your server can use it with a single line. Add a `[template]` section to `typst.toml` to offer it on the **New** page too; see [Publishing a template](packages.md#publishing-a-template). LaTeX projects cannot be published as packages.
