# Writing in the editor

The editor has two halves: the text you write on the left and a live preview of the pages on the right.

This page describes Typst documents. LaTeX documents have their own editor and toolbar, described in [LaTeX documents](latex.md).

![The editor with a live preview](../assets/previews/editor.png)

## Writing

- Typst code is colored so it is easy to read, and suggestions pop up as you type.
- In projects, bibliography (`.bib`), YAML (`.yml`, `.yaml`) and TOML (`.toml`) files get their own colors, and the comment shortcut uses the right comment mark for each. Other files, such as `.md` or `.txt`, open as plain text.
- Typing an opening bracket or quote adds the closing one for you. With text selected, typing `*`, `_`, `` ` ``, `$`, `(` and similar wraps the selection instead of replacing it.
- Mistakes are underlined, and the error bar along the bottom of the preview tells you what went wrong and, where possible, on which line. Click it to go to the mistake, or open its details to see every error, the code it is in, and hints from Typst.
- Smart features such as jumping to where something is defined, renaming and formatting are available to owners and editors.
- Type `@` to pick a label or a citation key from your bibliography files. In projects this works in every file and includes labels and entries from the whole project.

## The top bar

The buttons in the top right show only icons. Hover over one to see its name. Documents and projects share the same order:

| Button | What it does |
|---|---|
| Typst Docs, Typst Universe | Open the Typst documentation or package library in a new tab. |
| Version history | Documents only. In a project, use **File → Version History**. See [Version history](collaboration.md#version-history). |
| Present | Show the document as slides. See [Presenting](presenting.md). |
| Share | Choose who can open it. See [Sharing](sharing.md). |
| Publish as package | Projects only, for the owner. See [Packages](packages.md). |
| Outline | Shows or hides the outline on the left. See [Outline](#outline). |
| Comments | Opens the comments panel. |
| Editing or Suggesting | See [Suggesting changes](collaboration.md#suggesting-changes). |
| View | Chooses the view mode below. |
| Print or export | Print, or download a PDF, the source file, SVG or PNG. |

## View modes

The **View** button in the top bar chooses what the editor shows:

| Mode | What you see |
|---|---|
| Editor and preview | The text and the preview side by side. |
| Editor only | Just the text, with the full width to write in. |
| Preview only | Just the pages. Owners and editors can also type straight into them, see [Typing in the preview](#typing-in-the-preview). |

In **Editor and preview**, drag the line between the two to give either side more room, or double-click it to split them evenly again. With the line focused, the left and right arrow keys move it too.

In a Typst file, the editor and preview follow each other. Click in the text and the preview scrolls to that spot, marking it briefly. Click the preview and the cursor moves to the text it came from; in a project, its file opens first. Typing does not move the preview. While the document has an error, clicks use the last version that compiled.

### Typing in the preview

In **Preview only**, owners and editors of a Typst document or project can edit without the code editor. You can turn this off with **Type in the preview** in [your settings](settings.md#editor).

1. Click anywhere on a page. A blinking cursor appears at the nearest text, or at the start of an empty document.
2. Type, delete or use the arrow keys as usual. Undo, the toolbar, formatting shortcuts and live collaboration work the same as in the editor. The page updates as you type.
3. Type `/` for the [command list](#slash-commands), which opens at the cursor. With text selected, `/` applies a command to the selection.
4. Text that comes from code, such as a loop, an imported file or a computed value, cannot be typed over. Clicking it opens a small source window at that spot instead, so you can change the code.

| To | Do this |
|---|---|
| Select text | Drag over it, or hold ++shift++ while clicking or using the arrow keys |
| Select a word or a whole line of source text | Double-click or triple-click |
| Start a new paragraph or list item | ++enter++ |
| End a list | ++enter++ on an empty item |
| Break the line inside a paragraph | ++shift+enter++ |

Selecting text shows a small bar above it with formatting, **Comment** and more commands. Text with open comments is highlighted on the page; click it to open the thread. Other people's cursors and selections appear on the page with their names.

Tables and images have their own bar at the bottom of the page:

- **Tables**: click in a cell to type there, and use the bar to add or delete rows and columns. It works for tables with a plain number or list of `columns` and simple cells. Tables with merged cells or made by code need the source window.
- **Images**: click an image to change its width, such as `50%` or `6cm`, or its description, to open its code or to delete it.

Typst markup still works while you type, so `*bold*` becomes bold text. Find and replace opens in the source window.

If an edit causes an error, the pages keep showing the last version that worked, the cursor turns red, and an error bar appears along the bottom of the preview. Click the error to open the source window at the error and fix it there. Press ++escape++ or the close button to close the source window.

Suggestions while typing, hover help and go to definition only run while the code editor or the source window is open.

Your choice and the split are remembered in your browser. Viewers only ever see the preview.

### Preview in a separate window

Choose **Preview in new window** from the **View** button or the **View** menu to move the preview into its own window, for example on a second monitor. The editor gets the full width of its window. The preview window updates as you type, follows the cursor both ways as described above, and has its own zoom control. Close the preview window, or choose it again, to bring the preview back beside the editor. Choosing a view mode also brings it back.

If nothing opens, allow pop-ups for the site. The preview window closes when you leave the document or project.

## Outline

The outline lists the headings of a Typst or LaTeX document on the left side of the editor, indented by level, without labels or formatting. Click a heading to jump to it. The heading of the section your cursor is in is highlighted, and the list scrolls to keep it in view.

- Use the arrow next to a heading to fold its subsections, or the button at the top to fold or unfold all of them.
- Type in **Filter headings** to find a heading in a long document.
- With the outline focused, the up and down arrow keys move between headings, left and right fold and unfold, and Enter jumps.
- Drag the right edge of the outline to make it wider or narrower.

Turn it on or off with the **Outline** button in the top bar or **View → Outline**. The app remembers your choice for documents and projects. In a project it also works for Markdown files, see [Document outline](projects.md#document-outline).

## The toolbar

The formatting toolbar sits above the text:

- **Heading** sizes, **bold**, **italic**, **code** and **quote**.
- **Math** inline or on its own line.
- **Bullet** and **numbered** lists.
- **Upload** an image or font, and **Insert** (see below).
- **Document files**, the paperclip, lists the files this document uses.
- **Comment**, **Find** and **Search and replace**.
- **Font** picker and **Page settings** for paper size, margins, page numbers and more.
- **Preview controls** on the right: the page you are on, with buttons and a box to go to another page, and zoom (see [The preview](preview-and-export.md#the-preview)).

Hover over any button to see what it does and its keyboard shortcut. On a narrow screen, the formatting buttons scroll sideways (use the mouse wheel or swipe) while the preview controls stay in place, and the **Font** and **Page settings** labels shrink to icons.

## Function documentation

In a Typst file with the language server connected, hold the mouse over a function such as image or text to see its signature and documentation. Typst code in it is colored like your editor theme. **Open documentation** at the bottom opens the full documentation in a new tab and names the reference section it leads to, such as **Typst reference · Model**. Longer documentation scrolls inside the tooltip while that link stays visible. The tooltip uses a slightly contrasting shade of your editor theme, with a border and shadow to separate it from the code.

Hover documentation uses the same language-server connection as autocomplete. In development, the Vite proxy forwards the language-server WebSocket connection to the backend.

## Insert

The **Insert** button adds things at the cursor:

| Item | What it does |
|---|---|
| Image | Search the images in your drive (and, in a project, the project's own images), or upload a new one with the button, by dropping it in, or by pasting it. Picking a drive image in a project copies it into the project. Type to search, use the arrow keys to pick, and press ++enter++ to insert. |
| Table | Choose how many rows and columns, with an optional header row and caption. |
| Document | Include another document you own or that is shared with you. |
| Symbol | Search math and text symbols by name, such as "arrow" or "alpha". |
| Emoji | Search emoji by name. |

In a Typst file, the image and table dialogs have an optional **Caption** field. A caption wraps the insert in a figure; leaving it empty inserts the image or table on its own. The project toolbar also has an **Insert table** button.

In a project, inserted image paths are relative to the open file. For example, inserting an image stored as images/plot.png while editing chapters/intro.typ uses ../images/plot.png.

## Slash commands

![The slash command list](../assets/previews/slash_menu.png)

Type `/` at the start of a line or after a space to open a list of commands, such as headings, lists, tables, math, page breaks and comments. It also has actions for the whole document: switching between editing and suggesting, changing the view, exporting, printing, presenting, sharing, saving a version, page settings and citations. Keep typing to filter the list: letters do not need to be next to each other, so `pgbrk` finds **Page break**. Use the arrow keys to choose, ++enter++ or ++tab++ to run, and ++escape++ to close the list and keep what you typed. To type `/` without the list opening, turn off **Slash commands** in [your settings](settings.md#editor).

Select some text and press `/` to apply a command to it, for example to make it bold, turn it into a heading or a link, or comment on it. A search box opens so the selected text stays as it is.

Typst and LaTeX files each get their own commands. `//` comments and division like `a/b` do not open the list.

### Quick adds with a size

Type a size after the command to insert exactly that, then press ++enter++:

| Type | Inserts |
|---|---|
| `/table 4x5` | A table with 4 rows and 5 columns, plus a header row |
| `/matrix 3x3`, `/det 2` | A matrix or determinant |
| `/vector 4` | A column vector with 4 entries |
| `/cases 3` | A piecewise definition with 3 cases |
| `/aligned 4` | 4 equations lined up at `=` |
| `/list 6`, `/numbered 5` | A bullet or numbered list |
| `/columns 3` | Text in 3 columns (Typst only) |

A size on its own, such as `/3x4`, offers a table, a matrix and a determinant. Inside math, matrices, vectors, cases and aligned equations are inserted without new `$` signs.

## Math quick add

The **ƒ** button next to the math buttons opens a panel of math templates: fractions, roots, powers, sums, products, integrals, limits, derivatives, binomials, absolute values, norms, accents, sets and text in math. A template wraps the selected text, and adds `$` around itself when the cursor is not already in math. Under **With a size**, pick a matrix, determinant, vector, cases or aligned equations, enter the size and choose **Insert**. The same templates are in the `/` list under **Math**.

The table dialog also takes a typed number of rows and columns, up to 100 by 20.

## Find and replace

Press ++ctrl+f++ to search the document, or ++ctrl+h++ to search and replace. Both are also in the **Edit** menu.

## Formatting

Press ++shift+alt+f++ (++shift+option+f++ on a Mac), or choose **Edit → Format document**, to tidy up the indentation, spacing and line breaks of a Typst file. It works in documents and in every `.typ` file of a project. A file with syntax errors is left as it is until you fix them.

## Spell checking

Turn on spell checking in [your settings](settings.md#editor). It only checks your writing and skips code, math, labels and links. Right-click a marked word for suggestions.

## Keyboard shortcuts

Click **Shortcuts** in the footer to open a reference above the bar. It lists the editor shortcuts, and in a project also the project ones, using your platform's labels: Cmd on macOS and Ctrl on Windows/Linux. Editor actions reflect your configured keybinds. Click outside the reference or press Escape to close it.

These are the shortcuts out of the box. On a Mac, use ++cmd++ instead of ++ctrl++. You can change most of them in [your settings](settings.md#keybinds).

| Shortcut | Action |
|---|---|
| ++ctrl+s++ | Save a version (in a project, a snapshot of every file) |
| ++ctrl+b++ | Bold |
| ++ctrl+i++ | Italic |
| ++ctrl+e++ | Inline code |
| ++ctrl+m++ | Inline math |
| ++ctrl+slash++ | Turn the selected lines into comments, or back |
| ++ctrl+f++ | Find |
| ++ctrl+h++ | Find and replace |
| ++ctrl+alt+m++ | Comment on the selected text |
| ++shift+alt+f++ | Format a Typst file |
| ++ctrl+z++ and ++ctrl+y++ | Undo and redo |

## Saving

Everything you type is saved automatically every few seconds. **Versions**, which are snapshots you can go back to, are saved when people leave the document or when you press ++ctrl+s++. See [Version history](collaboration.md#version-history). Projects keep versions of the whole project. See [Projects](projects.md#version-history).
