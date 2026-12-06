# Fonts

Open **Site settings → Fonts**.

## Server fonts

Fonts you add here work in every Typst and LaTeX document and project on the server, for everyone. Choose **Add fonts** to upload font files or a ZIP, or to add a family from Google Fonts. Remove a whole family with its delete button, or one style with the cross on it.

Server fonts do not count toward anyone's storage. People can also add their own fonts in **Settings → Fonts**, and team owners and admins can add fonts for their team. See [Fonts and images](../guide/fonts-and-images.md#fonts).

Adding and removing server fonts is recorded in the [audit log](security.md#audit-log).

## Google Fonts

**Allow Google Fonts import** lets people add families from Google Fonts. The server, not the browser, downloads the files from `fonts.google.com`, `fonts.googleapis.com` and `fonts.gstatic.com`, and no key is needed. Turn it off on servers without internet access, or if the server should not contact Google. Uploading font files keeps working either way.

## Fonts from before

Font files that people had uploaded to their drive are moved into their own fonts once, when the server first starts with this version. Files that are not valid fonts stay in the drive, and the server log says how many were moved.
