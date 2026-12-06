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

## Search Everywhere

Press **Cmd+P** on macOS or **Ctrl+P** on Windows/Linux to open Search Everywhere: one window for files, commands and the text of every file. It opens near the top of the editor without dimming or blurring it. Drag it by its tab bar to move it; it reopens where you left it. Escape or a click outside closes it. While it is open, typing goes into its search field and the editor behind it stays inactive.

The window has four tabs that share one search field. Press Tab or Shift+Tab in the search field to switch between them, or click one.

- **All** shows the first few matching files, commands and text matches in separate groups, with a count when there are more. With an empty search it lists only recently opened files and open tabs.
- **Files** includes all project files: text, images, PDFs, fonts and other assets. Selecting an image or PDF opens its preview; other assets offer a download. Open editor tabs, then recently opened files, appear first when the search is empty. Press **Cmd+P** or **Ctrl+P** again while the window is open to jump here.
- **Commands** shows the same commands as the editor's slash palette, grouped by type. For example, typing **bold** filters to Bold, and Enter runs it at the editor's current selection. Commands need a text file you can edit to be open. Typing **/** at the start of the search in any other tab switches here; the slash itself is not kept. Press Backspace in an empty Commands search to return to All. Typing **/** directly in the editor still opens its slash command palette.
- **Text** searches the text of every text file in the project. Open it directly with **Cmd+Shift+F** on macOS or **Ctrl+Shift+F** on Windows/Linux, with **File > Find in Files**, or by running **Find in Files** from the commands.

Use the arrow keys to choose a result and Enter to open a file, run a command or jump to a text match.

### Finding text

In the **Text** tab, type at least two characters to search as you type. The buttons next to the search field turn on **Match case** (`Aa`), **Whole words** (`W`) and **Regex** (`.*`). With Regex on, a single character is enough, `^` and `$` match at the start and end of every line, and an invalid pattern shows an error instead of results. The title bar counts the matches and the files they are in; after 1000 matches the list stops and asks you to refine the search. A slash is ordinary search text in this tab.

Each result shows the matching line with the match highlighted, and the file name and line number on the right. The pane below the list previews a few lines around the selected match. Press Enter or double-click a result to close the window, open the file, select the match and highlight the search in the editor; viewers jump to the match in the preview instead. Results update while you or your collaborators edit. Text matches in the **All** tab use a plain search that ignores case and the three buttons.

### Replacing text

Click the Replace button at the end of the search field, choose **File > Replace in Files**, run **Replace in Files** from the commands, or press **Cmd+Shift+H** on macOS or **Ctrl+Shift+H** on Windows/Linux. Type the new text in **Replace with**. Each result then shows the old text struck through next to the new text, and the preview shows the line after the replacement. With Regex on, `$1`, `$&` and the other `String.replace` patterns insert the matched groups and see the text around the match; without Regex the text is inserted as typed.

Every match has a checkbox. Clear it, or select the result in the list and press Space, to skip that match. **Replace** (or Enter in the **Replace with** field) replaces the selected match and moves to the next one; **Replace all** replaces every ticked match. Only the matches shown in the list are replaced: if a collaborator changed a match so that it no longer matches, it is skipped and the window tells you how many were skipped. Each **Replace all** is a single undo step in every file it changed: press **Cmd+Z** or **Ctrl+Z** in a file to revert it there.

Replace is available to owners and editors. In Suggesting mode the Replace button is disabled; switch to Editing to replace. Finding text works for everyone who can open the project.

## Document outline

The **Outline** panel lists the headings of the active Typst, LaTeX or Markdown file. It opens on the left, next to the file tree, and works as described in [Outline](editor.md#outline): folding, filtering, keyboard use and the highlighted current section. Click a heading to jump to it in the editor.

Turn it on or off with the outline button in the header or **View → Outline**. The app remembers your choice. The outline updates as the file changes.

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
