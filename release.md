## Before you update

- Back up first. The database is upgraded when the server starts.
- Virus scanning and grammar checking are optional and off until set up. Set `CLAMAV_ADDRESS` to scan uploads with ClamAV, and `LANGUAGETOOL_URL` to check grammar with your own LanguageTool server. See the configuration docs.
- The desktop app needs this release for notifications, mentions, snippets, grammar checking, tags and recent items.

## Additions

- Notifications, mentions and assigned comments (f1b81aa)
- Webhooks with Discord and Slack messages (8747f44)
- Personal and team snippets (e7f079f)
- Tags and recent items in the drive, and remembered recent searches (38d3911, e16355e)
- Table editor, writing goals with a focus mode, image paste and drop, undo toasts and grammar checking (438d871)
- Drawing templates, saved libraries and new drawings from the editor (cf0f1bd)
- Importing Word, Google Docs and Notion as projects, and finding the Overleaf main file (d1022de)
- Downloading the drive, and scheduled backups to WebDAV and S3 (3ed9d31)
- Opening the drive over WebDAV with app passwords (39fa467)
- LDAP sign-in and SAML setup docs (cfb8e9f)
- Virus scanning of uploads with ClamAV (8c5e942)
- Vim and Emacs keybinding modes (#70) (b533a41)
- An editor setting to turn off the slash command palette (#69) (655af27)
- Preview controls, and editor toolbars that fit small screens (2646884)
- Light and dark logos, with an optional logo background (cb61841)

## Updates

- Sharing and access work the same way in every view (1207469)
- Reorganized the server into http, security and integrations modules (4ed1b42)
- Updated dependencies (988af06)
- Faster Docker image builds (92647e2, 1816eee, 35b198f)

## Fixes

- Reading share info needs access to the item (f908e47)

## Thanks

Thanks to @Simsva for #70 and @oskardotglobal for #69.

**Full Changelog**: https://github.com/SirBlobby/Typserif/compare/2.4.1...2.5.0
