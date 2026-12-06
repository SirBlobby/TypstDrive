## Before you update

- Back up first. The database is upgraded when the server starts.
- The repository is now [SirBlobby/Typserif](https://github.com/SirBlobby/Typserif) and the Docker image is `ghcr.io/sirblobby/typserif`. Change the image in `docker-compose.yml` to keep getting updates.
- The built-in database file `/data/typstdrive.db` is renamed to `/data/typserif.db` on start. If you set `DATABASE_URL` yourself, it is used as it is.
- New uploads in object storage go into the `typserif` folder, and Redis channels start with `typserif`. Set `S3_PREFIX` or `REDIS_CHANNEL_PREFIX` to keep the old names. Existing files are still found.
- See [moving from TypstDrive](https://sirblobby.github.io/Typserif/self-hosting/updates-and-backups/#moving-from-typstdrive).

## Additions

- Drawings with Excalidraw, edited together live, with version history and public image links. Drawings can be inserted into documents as images (c781783)
- Reference libraries for people and teams, with a References page and citing from any document (c781783)
- Custom homepage for the server, written in HTML and CSS with `{{data.something}}` templates, a starter page and a live preview (c781783)
- Font libraries for people, teams and the server (5028db2)
- Team namespaces for packages (#63) (7e59234, 4ddf059)
- Search Everywhere, combining the file switcher and Find in Files (#65) (9f29e32)
- Outline panel that can be turned on and off, with folding, filtering and the current section highlighted (d0b854a, 711a845)
- Suggestions by name and email when sharing and adding team members (69e9d3e)
- Math quick adds in the toolbar and the `/` list: fractions, roots, sums, integrals, limits, derivatives, accents and more (0e23081)
- Sized inserts such as `/table 4x5`, `/matrix 3x3`, `/cases 3` and `/list 6`, and typed sizes in the table dialog (0e23081)
- Uploading `.excalidraw` files to the drive creates drawings (ffc14f2)
- A compact **New** panel in the drive replaces the long new document menu (446ecce)

## Updates

- Renamed the repository, the Docker image and the default storage names from TypstDrive to Typserif
- Unsaved edits are kept in the browser, shown in the editor and sent when reconnecting (940d8c1, 5c14de8, ce6e956)
- Collaborator pictures show who is editing in a tooltip (6cfd72a)
- The hover docs link names the reference section (#64) (c0073ba)
- The login page no longer shows the site footer
- The starter homepage shows live collaboration, links the documentation and fits the top bar on phones (33dd5f0, f7bb8ed, d93cfe1)

## Fixes

- Choosing a font keeps the rest of the `set text` rule (f9c88b9)
- Font files missing from storage are shown in the font library (b72e1d7)
- Drawings open with their content the first time, without a reload (c781783)
- Profile pictures show in the admin user list (8f15c73)
- Failed drive uploads say which file failed and why (ffc14f2)

## Thanks

Thanks to @oskardotglobal for #63 to #65.

**Full Changelog**: https://github.com/SirBlobby/Typserif/compare/2.4.0...2.4.1
