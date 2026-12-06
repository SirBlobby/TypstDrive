# Fonts and images

Add fonts once and use them in all of your documents and projects. Upload pictures and use them by name.

## Fonts

Your fonts live in **Settings → Fonts**. Choose **Add fonts**, then:

- **Upload**: drop in font files or a ZIP. Add every style of a family at once, such as regular, bold and italic. Typserif reads each file's family name, weight and style and groups them into families for you. `.ttf`, `.otf`, `.ttc` and `.otc` files work. Web fonts (`.woff`, `.woff2`) cannot be used and are skipped with a message.
- **Google Fonts**: search for a family and choose **Add**. The server downloads every weight and italic of it. No account or key is needed.

Use a font by its family name, as shown in the list and in the editor's font picker. The picker groups fonts as your fonts (or the team's or owner's fonts for a document someone else owns) and the server's fonts:

```typst
#set text(font: "Noto Sans")
```

```latex
\usepackage{fontspec}
\setmainfont{Noto Sans}
```

Typst picks the right style when you write `*bold*` or `_italic_`, and LaTeX does the same for `\textbf` and `\textit`. See [Fonts with fontspec](../learn/latex/layout.md#fonts-with-fontspec).

### Which fonts a document can use

A document or project can use:

- the fonts your administrator added for the whole server,
- the fonts of its owner: your fonts for your own documents, or the team's fonts for a team's document (see [Team spaces](teams.md)),
- Typst's own fonts, an emoji font and any fonts installed on the server,
- font files inside a project.

Everyone who opens a document sees it with the same fonts, whoever they are.

Font files you upload to the drive, or to a document with the upload button, go into your fonts instead. Font files that were in drives before are moved there automatically. Your fonts count toward your storage, and your administrator may set a limit on how much you can store.

## Uploading

Upload pictures and other files from the drive with **Upload**, or with the upload button in the editor toolbar.

## Images

Use an uploaded image by its file name:

```typst
#image("logo.png", width: 50%)
```

Or choose **Insert → Image** in the editor, or type `/image`, to search your images and pick one. The same window uploads a new image from a button, by dropping it in, or by pasting it. In a project, picking an image from your drive copies it into the project so everyone can see it. Images from the web work as well:

```typst
#image("https://example.com/logo.png", width: 50%)
```

## Files in shared documents

When you share a document, it keeps using your fonts. The other people can also use the files linked to that document and files in folders you shared with them. Your other files stay private.

The paperclip button in the editor shows the files a document uses. If some of them are not shared yet, the paperclip shows a dot and **Share these files** fixes it in one click. See [Document files](sharing.md#document-files).
