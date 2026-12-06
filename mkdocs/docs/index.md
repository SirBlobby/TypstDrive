# Welcome to Typserif

Typserif is a place to write, organize and share [Typst](https://typst.app/) documents from your web browser. Think of it as a shared drive and a document editor in one: you write on the left, see the finished pages on the right, and invite other people to work on the same document with you at the same time.

You run Typserif on your own server, so your documents stay with you.

![The Typserif editor with a live preview](assets/previews/editor.png)

!!! info "TypstDrive is now Typserif"
    Typserif used to be called TypstDrive. The repository is now [SirBlobby/Typserif](https://github.com/SirBlobby/Typserif) and the Docker image is `ghcr.io/sirblobby/typserif`. Existing installs keep their data: see [moving from TypstDrive](self-hosting/updates-and-backups.md#moving-from-typstdrive). Share ideas in [issue #43](https://github.com/SirBlobby/Typserif/issues/43) or on the [Discord](https://discord.gg/gRsKdTYj7A).

!!! info "Not an official Typst product"
    Typserif is a community project. It is not affiliated with, endorsed by, or supported by the official Typst project. It uses the open-source Typst compiler to turn your writing into finished documents. See [About and disclaimer](about.md).

## What you can do

**Write**
:   A comfortable editor with syntax colors, suggestions as you type, a formatting toolbar, find and replace, spell checking, a `/` command list and shortcuts you can change. The preview updates as you type, and you can show the editor, the preview or both. With only the preview open, write on the pages themselves, with formatting, the `/` command list, tables, images and comments.

**LaTeX too**
:   Write [LaTeX documents and projects](guide/latex.md) with their own editor and toolbar, compiled by a real TeX engine that fetches the packages you use.

**Organize**
:   Folders with colors, a search bar with filters that can also look inside your documents, sorting, a grid or list view, stars for the things you open most, one-click duplicates, and a trash to restore anything deleted by mistake.

**Work together**
:   Several people can type in the same document at once and see each other's cursors. Leave comments, suggest changes for someone else to accept in documents and projects, and look back through the version history.

**Share**
:   Share with people by email as editors, suggesters or viewers, or send a link that anyone can open, with an optional password and expiry date.

**Start quickly**
:   Begin a paper, thesis, CV or slides from any [template](guide/templates.md) on your server or Typst Universe, with search, filters, previews and authors filled in from ORCID.

**Go bigger**
:   Projects hold many files for books, theses and templates, with Search Everywhere to find files, commands and text, Replace in Files and an outline to get around. Turn a project into a [package or template](guide/packages.md) that everyone on your server can use.

**Git sync**
:   Import a project from GitHub, GitLab or any Git server, pull changes and push your own as commits. Only the document files are copied, so large repositories are fine. See [Git sync](guide/git.md).

**Draw and cite**
:   Sketch diagrams together with [Excalidraw](guide/drawings.md) and use them as images, and keep your [references](guide/citations.md) in a library you can cite from any document.

**Draw and cite**
:   Sketch diagrams together with [Excalidraw](guide/drawings.md) and use them as images, and keep your [references](guide/citations.md) in a library you can cite from any document.

**Make it yours**
:   Pick a color theme in light or dark mode, use [themes](admin/themes.md) your administrator added, or make your own with color pickers or a YAML file.

**Finish**
:   Export to PDF, PNG, SVG, HTML, Markdown, Word or LaTeX, from the editor or straight from your drive, or present your slides full screen and draw on them while you talk.

**Teams**
:   Team spaces are shared drives that belong to a group instead of one person, with their own icon and color.

**Take it offline**
:   The [Typserif Desktop](guide/desktop.md) app keeps your Typserif documents in sync on your computer.

## Where to go next

<div class="grid cards" markdown>

- **New to Typserif?**

    ---

    Write [your first document](start/first-document.md) in a few minutes, then take a quick look at [how Typst works](start/typst-primer.md).

- **Learn Typst or LaTeX**

    ---

    The [Learn](learn/index.md) guides teach both languages step by step, from the first paragraph to your own templates.

- **Learn every feature**

    ---

    The [User Guide](guide/index.md) explains the drive, the editor, sharing, teams and everything else, one topic at a time.

- **Run your own server**

    ---

    [Self-Hosting](self-hosting/index.md) walks you through installing Typserif with Docker, adding HTTPS and keeping it backed up.

- **Look after a server**

    ---

    [Administration](admin/index.md) covers users, sign-in rules, branding, storage limits and more.

</div>
