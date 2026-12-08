# Drawings

Sketch diagrams, figures and whiteboards with [Excalidraw](https://excalidraw.com) inside Typserif, and use them in your documents.

## Creating a drawing

In the drive, choose **New** and then **Drawing**. Drawings live in your drive like documents: put them in folders, star, share, move to the trash and restore them the same way. Click the title at the top to rename a drawing.

### Templates

**Create drawing** offers a few starting points: **Blank**, **Flowchart**, **Mind map** and **Timeline**. To reuse one of your own drawings, choose **Use as template for new drawings** in its menu. It is then listed under **Your templates** for everyone who can open it, and new drawings start as a copy of it.

### Library

Excalidraw's library panel keeps shapes you reuse. Your library is saved with your account, so it is the same on every device. Drawings in a team space use the team's library instead, shared with everyone in the team; members who are not viewers can add to it.

## Drawing together

Everyone you share a drawing with as an editor can draw at the same moment. You see their changes as they happen, their pointers with their names, and what they have selected. Their pictures appear at the top, and hovering over one shows who it is. Viewers watch the drawing live but cannot change it.

When two people change the same shape at the same moment, the later change wins. Changes to different shapes are always kept.

If your connection drops, keep drawing. The footer shows **Not saved, reconnecting...** and your changes are sent when the connection is back, as in documents. See [the FAQ](../faq.md).

## Version history

Choose **Version history** in the drawing's menu. A version is saved when people leave the drawing after changing it, and you can save a named one at any time with **Save version**. Choose a version to see it, and **Restore this version** to bring it back for everyone who has the drawing open. Shapes added since that version are removed, and the drawing as it was just before is kept as a version, so a restore can be undone. Your administrator decides how many versions are kept.

## Using a drawing in a document

Every drawing can be used as a picture, named after the drawing: the drawing **Math** is `Math.svg`. Spaces and characters such as `/` become `-`. Nothing extra appears in your drive; the picture is made from the latest version of the drawing each time the document compiles.

The easiest way is **Insert → Image** in the editor, or `/image`: drawings are listed under **Drawings**. To start a new figure while writing, choose **Insert → New drawing** or `/new drawing`: the drawing opens in a new tab and its picture is already in your document. Or write it yourself:

```typst
#image("Math.svg", width: 80%)
```

LaTeX cannot use SVG pictures. Choose **Also keep a PNG version (for LaTeX)** in the drawing's menu, then:

```latex
\includegraphics[width=0.8\linewidth]{Math.png}
```

The drawing's menu shows the name to use. If you rename the drawing, change the name in documents that use it.

Documents and projects can use the drawings of their owner: your drawings in your documents, a team's drawings in the team's documents. People who can edit a document only see drawings that are shared with them; people who read it see the drawings it uses. A file in a project with the same name takes the place of the drawing.

Pictures saved by earlier versions of Typserif as separate `.svg` and `.png` files in your drive are moved to the trash the next time you open the drawing.

## Public image links

In **Share**, the public links of a drawing are images instead of PDF and slides. Turn on **Image** and pick a link name to get:

- `/image/name.svg`, the latest picture of the drawing,
- `/image/name.png`, when **Also keep a PNG version** is on in the drawing's menu.

The links always show the latest version, without signing in, so you can put them in a website, a README or a slide. Your administrator decides whether public links are allowed; drawing images follow the same switch as public PDFs.

## Excalidraw files

- **Upload** in the drive turns an `.excalidraw` file into a new drawing named after the file, with its shapes, layers and pictures.
- **Download .excalidraw** in the menu saves the drawing as a file you can open on excalidraw.com or in other Excalidraw apps.
- **Add from .excalidraw file** adds the shapes of an Excalidraw file to the drawing.
- Downloading a folder from the drive includes its drawings as `.excalidraw` files.
