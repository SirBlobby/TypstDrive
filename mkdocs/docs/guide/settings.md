# Your settings

Open **Settings** from the account menu in the top right.

![The settings page](../assets/previews/settings.png)

## Account

- **Profile picture**: hover over it and choose an image, then drag and zoom to crop it.
- **Username**, **email** and **password**. Your administrator may lock the username or email. Changing your email asks for your current password. Usernames are unique: capital letters are ignored, and names that give the same [package namespace](packages.md#your-namespace), such as `ana.b` and `ana-b`, count as the same.
- If email is set up, a badge shows whether your address is confirmed, with a button to send the confirmation again.
- Accounts made with single sign-on have no password until you choose **Set a password**.

Changing your password signs you out of your other browsers.

## Security

- **Two-factor authentication** asks for a second code after your password, an email sign-in code or single sign-on. Choose one:
    - **Authenticator app**: scan the QR code with an app such as Google Authenticator, Microsoft Authenticator, 1Password or Bitwarden, then enter the code it shows.
    - **Email codes**: a 6-digit code is emailed each time you sign in. This needs a verified email address and email set up on the server. A sign-in with an email code does not ask for a second email code.

    When you turn it on you get 10 **backup codes**. Each one works once in place of a code, so keep them somewhere safe. **New backup codes** replaces them, and **Turn off** removes two-factor. Both need a current code or a backup code. The desktop app cannot sign in with a password while two-factor is on; sign it in through the browser instead.
- **Active sessions** lists every browser signed in to your account. Sign out of one, or **Sign out everywhere else**. Documents open in those browsers are disconnected at once.
- **Connected accounts** lets you link or unlink Google, GitHub or your organization's sign-in. You always need at least one way left to sign in.

**App passwords** let programs that cannot use your normal sign-in, such as a [WebDAV drive](drive.md#opening-the-drive-as-a-network-drive-webdav), reach your files. Each password is shown once; revoke it when you stop using that program.

## Appearance

Choose a color theme and switch between light and dark. The picker lists the built-in themes (Cerberus, Catppuccin, Arch Linux and Sandstone), any **Site themes** your administrator added, and **Your themes**. New browsers start with Cerberus in dark mode. For easier reading, change the text size or turn on high contrast.

These choices are saved in your browser, so each computer can look different.

### Your own themes

Under **Your themes**, choose **New theme** to make a theme with color pickers, or **Upload YAML** to use a theme file. Each theme has a light and a dark version and a live preview. You can edit, download or delete your themes at any time, and keep up to 20. Your themes are saved to your account, so they are available on every browser you sign in to. See [Themes](../admin/themes.md#yaml-format) for the file format.

A theme changes colors only. Your server's name, logo and accent color stay as your administrator set them. **Your themes** is hidden if your administrator turned personal themes off.

## Editor

Also saved in your browser:

- **Font** and **font size** for the text you type, with a preview.
- **Spell checker** and its language. If your server has a grammar checker, **Check grammar and style** underlines grammar, punctuation and style mistakes in blue. Hover over one to pick a fix or ignore it.
- **Format on save** tidies Typst files each time you save a version.
- **Writing goals and focus mode** adds a word goal per document to the footer and a focus mode that shows only your text.
- **Line numbers**, and a **minimap** that shows the whole file on the right, in three sizes.
- **Editing**: **word wrap**, the **indent size** used when you press ++tab++ (2 or 4 spaces), **close brackets and quotes**, which types the closing bracket or quote for you and wraps selected text, and **slash commands**. Turn slash commands off to type `/` without the [command list](editor.md#slash-commands) opening. **Keybind mode** selects other editor keybinds to mirror, such as Vim and Emacs.
- **Tabs** in projects: turn **multiple tabs** off so opening a file replaces the current one, choose whether your tabs **reopen** when you come back to a project, and set the **most open tabs**. When you open one more, the oldest tab closes.
- **Preview**: **sync editor and preview** (clicking in the editor scrolls the preview there, and clicking the preview jumps to the source), **type in the preview** (edit on the pages in [Preview only](editor.md#typing-in-the-preview)), and the **error bar**: one line, with details, or hidden.

### Keybinds

Change the editor's keyboard shortcuts. Applies separately from the keybind mode specified above.

1. Click the shortcut you want to change.
2. Press the new key combination. Shortcuts need ++ctrl++, ++alt++ or ++cmd++, or a function key.
3. Press ++esc++ to cancel, or ++backspace++ to remove the shortcut.

Two actions sharing the same shortcut are marked in red. The restore button next to a shortcut puts back its default, and **Reset keybinds** restores them all. New shortcuts apply the next time you open a document.

## Notifications

Choose which notifications also reach you by email: mentions, assigned comments, replies, comments on your items and items shared with you. Each can be sent right away, gathered in a daily summary, or not sent. The bell in the top bar always shows them. See [Notifications](collaboration.md#notifications).

## Snippets

Snippets are pieces of text you type often, such as a theorem box, a letter heading or a table you reuse.

1. Choose **New snippet** and give it a name and a short **shortcut** such as `thm`.
2. Write the text. Put `$1`, `$2` and so on where the cursor should stop: after inserting, press ++tab++ to move to the next one.
3. Pick whether it is for Typst, LaTeX or all files, and whether it is only yours or belongs to one of your teams. Team snippets are shared with everyone in the team; members who are not viewers can change them.

In the editor, type `/` and find the snippet under **Snippets**, or type its shortcut and pick it from the suggestions.

## Fonts

Your own fonts. Add them by uploading font files or a ZIP, or from Google Fonts, and use them in all your documents and projects. See [Fonts and images](fonts-and-images.md#fonts).

## Storage

How much space your documents and files use, and your limit if there is one.

The **Trash** card shows how many items are in your trash and how long they are kept. **Open trash** goes to the [trash](drive.md#trash), and **Empty trash** deletes everything in it for good.

## Backups

- **Download ZIP** saves your whole drive at once: documents as `.typ` and `.tex` files, projects as folders, drawings as `.excalidraw` files and uploads as they are. In a team space it downloads the team's drive.
- **New backup** sends a ZIP of your drive or a team's drive to another place every day or week, and keeps the last few, deleting older ones it made:
    - **WebDAV**, such as a Nextcloud or ownCloud folder or a NAS. Use the folder's WebDAV address and an app password.
    - **S3-compatible** storage, such as Amazon S3, Backblaze B2, Cloudflare R2 or MinIO, with an access key.
- **Back up now** runs one straight away; the list shows when each backup last ran and whether it worked. Passwords and keys are stored encrypted.
- Addresses on private networks are refused unless your administrator allows them with `REMOTE_URLS_ALLOW_PRIVATE`.

## Public links

Every [public link](sharing.md#public-links) you own, with the document or project it serves, its formats and how often each was opened. Open, rename or remove links here. Create new ones and change formats from the **Share** dialog.

## Citations

Connect or disconnect your Zotero account with a Zotero API key. See [Citations](citations.md#sync-from-zotero).

## Git

Save access tokens for GitHub and GitLab, including GitHub Enterprise and self-hosted GitLab, so you do not have to paste one every time you link or import a project. Typserif checks each token with the host before saving it, shows only its last four characters afterwards, and keeps it encrypted. Saving a new token for the same server replaces the old one and updates every project that uses it. See [Git sync](git.md#saved-accounts).

The **SSH key** card creates the SSH key Typserif uses for repositories linked over SSH and shows its public key. See [Link over SSH](git.md#link-over-ssh).

## API keys

Keys let your own programs and scripts turn Typst and LaTeX into PDFs and images through Typserif. Create, renew and delete keys here, and watch how much they are used. A new key is only shown once, so copy it straight away. See the [API overview](../api/index.md).

## Webhooks

A webhook sends a message to another service when something happens: a comment or reply on your items, a mention of you, something shared with you, or a new document, drawing or project. Paste a Discord or Slack webhook address to get a chat message, or any other address to get JSON.

- Choose **New webhook**, give it a name and address, and pick the events. Team owners and members can add webhooks for a team's items.
- **Send test** sends a test message. **Deliveries** shows the last 25 attempts and their results. Failed deliveries are tried again twice.
- Other services can check that a request came from your server: the `X-Typserif-Signature` header is `sha256=` followed by the HMAC-SHA256 of the request body, keyed with the webhook's **Secret**.
- Addresses on private networks are refused unless your administrator allows them with `REMOTE_URLS_ALLOW_PRIVATE`.

## Devices

The [Typserif Desktop](desktop.md) apps signed in to your account, and whether they are online right now. **Revoke** signs a device out immediately.
