## Before you update

- Back up first. The database is not changed by this release.
- TypstDrive is now called Typserif in the app, the code and the documentation. The repository, the Docker image and existing `docker-compose.yml` files keep working as they are.
- `Ctrl+P` now opens the file switcher in projects. Printing stays in the **File** menu.
- `typserif` is now a reserved name.

## Updates

- Renamed TypstDrive to Typserif, with a new icon (699e251, 11de45a)
- Added comments, other people's cursors, simple tables and images, and a formatting bar to writing in the preview (39ee7db, 8cd172d, 4d55ec5)
- Kept a separate undo history for each open file (#53) (73c4162)
- Kept sidebar data visible while moving between pages (#52) (a78ff44)
- Highlighted the whole folder while dragging files (#55) (a0a8bb3)
- Moved the branding credit above the document footer, and hid it in the editors and on public slides (#50) (5614a79, 4ed9ff0, 72e86bd)
- Updated the documentation, the Alpine base image and the web packages (699e251, 181913d)

## Additions

- Find in Files across a project (#57) (add27f3)
- File switcher with slash command search (#56) (57224af)
- Document outline panel that can be resized (#60) (c553f52)
- Typst documentation on hover, with highlighted code (#62) (12f8e67, 12f733f)
- Keyboard shortcuts reference in the footer (#61) (2177544)
- Project editor tabs that can be dragged to reorder (#54) (7a17dd6)
- Uploaded ZIP files are unpacked, and uploads go into the selected folder (#49) (685b91a)
- Captions for inserted images, and LaTeX figures (#58) (efb6277, ecb7493)
- `HOST` setting for the listen address, with optional IPv6 (#59) (c175d30, ecab68f)
- Desktop API routes for templates, packages, stars, trash, search, storage, sharing, custom themes and live previews (108ebae, f90c273, deacaa2)

## Fixes

- Fixed relative paths for inserted images (#58) (efb6277)
- Fixed the drive layout moving between sidebar views (#51) (4e6661f)
- Fixed editor tooltips covering the toolbar and the split divider (79332c9)
- Cleaned language server HTML and SVG attributes more strictly (941018c, 0472576)
- Kept tokens out of logs and sign-in errors out of the address (9fd8623, 82b6363)
- Protected email changes, limited registration and wrong current password guesses (f17407d, 21f1b35)
- Kept setup closed on database errors, and checked the session when connecting an account (4378879, 95cc203)
- Grouped compile limits by IPv6 network and showed IPv4 clients by their IPv4 address (03b4ae3, 5b9d01f)

## Thanks

Thanks to @h4ckua11 for #53 to #58 and #60 to #62, @oskardotglobal for #49 to #52, and @mission-deny-the-mission for #59.

**Full Changelog**: https://github.com/SirBlobby/TypstDrive/compare/2.3.3...2.4.0
