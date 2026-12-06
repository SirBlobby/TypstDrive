# Questions and answers

## Using Typserif

??? question "Do I need to know Typst?"
    No. The toolbar has buttons for headings, bold, lists, math, tables and images, and the preview shows the result straight away. [A short Typst primer](start/typst-primer.md) covers the basics in a few minutes, and the [Learn](learn/index.md) guides teach Typst and LaTeX step by step.

??? question "Do I need to save?"
    No. Everything is saved automatically every few seconds. Pressing ++ctrl+s++ saves a named point in the [version history](guide/collaboration.md#version-history) that you can go back to.

??? question "Can I write LaTeX?"
    Yes. Pick **LaTeX** as the language when you create a document or project. It is compiled by a real TeX engine, so packages, `\input` and BibTeX bibliographies work. Shell escape and Biber do not. See [LaTeX documents](guide/latex.md). If the LaTeX choices are missing, your administrator has [turned LaTeX off](admin/latex.md).

??? question "How do I find text inside my documents?"
    Type `doc:` followed by the phrase in the search bar and press ++enter++. See [Searching](guide/drive.md#searching).

??? question "Can I use templates from Typst Universe?"
    Yes. Choose **New → From template** in your drive to browse them and start a new document or project from one. See [Templates](guide/templates.md). You can also import them as usual, for example `#import "@preview/charged-ieee:0.1.4": ieee`, and publish your own templates for your server.

??? question "How do I publish my own template?"
    Add a `[template]` section to a project's `typst.toml` and choose **File → Publish as Package**. See [Publishing a template](guide/packages.md#publishing-a-template).

??? question "Why does my package import start with a username?"
    Every person and team has their own namespace, so two people can use the same package name. Imports that start with `@typstdrive` still work for packages published before this. See [Packages](guide/packages.md#your-namespace).

??? question "My font is not working."
    Use the family name shown in the editor's font picker or in **Settings → Fonts**, not the file name. Add every style you use, such as bold and italic, or add the family from Google Fonts to get all of them. See [Fonts and images](guide/fonts-and-images.md).

??? question "I shared a document, but the other person sees missing images."
    The images are probably not shared with them yet. Open the paperclip button in the editor and choose **Share these files**. See [Document files](guide/sharing.md#document-files).

??? question "Can I work offline?"
    Yes, with the [Typserif Desktop](guide/desktop.md) app for Linux, Windows and macOS. It keeps documents on your computer and syncs them when you are back online.

??? question "What happens if my connection drops while I write in the browser?"
    Keep writing. The footer shows **Not saved, reconnecting...** until the connection is back, then sends your changes and shows **Document synced** again. If you try to close or leave the page before that, the browser asks you first. If the page is closed anyway, the browser keeps the changes that were not sent, and sends them the next time you open the document or project on this computer, as long as that is within 30 days. If your session ended in the meantime, the footer asks you to sign in again.

??? question "Can I keep my documents in Git?"
    Yes. Import a repository with **New → From Git**, or link an existing project with **File → Git Sync**. You can pull changes and push your own as commits. See [Git sync](guide/git.md).

??? question "I deleted something by mistake."
    Open **Trash** in the drive sidebar and choose **Restore**. Deleted items stay there for 30 days, or however long your administrator chose. See [Trash](guide/drive.md#trash).

??? question "I forgot my password."
    Choose **Forgot password** on the sign-in page if your server has email set up. Otherwise ask an administrator to set a new one.

## Running a server

??? question "How do I see how busy the server is?"
    **Site Settings → System → Performance** shows uptime, CPU, memory and disk, live-editing activity, and how long page loads, server responses and Typst and LaTeX compiles take. See [Server, performance and about](admin/server.md#performance).

??? question "How many people can one server handle?"
    A small server with 1 CPU and 1 GB of memory is fine for a handful of people writing at the same time. Add more memory for larger groups. For very large installs, see [Bigger installs](self-hosting/scaling.md).

??? question "Everyone gets signed out when I restart."
    Set `COOKIE_SECRET` to a fixed value. See [Install with Docker](self-hosting/install.md#2-create-a-secret).

??? question "Live editing does not work behind my proxy."
    Your reverse proxy needs to pass WebSocket connections through. See [HTTPS and reverse proxies](self-hosting/reverse-proxy.md).

??? question "Sign in with Google or my company login fails."
    Check that `PUBLIC_URL` matches the address in the browser exactly, including `https://`, and that the redirect URL registered with the provider matches the one shown in **Site Settings → Security → Authentication**.

??? question "Emails never arrive."
    Use **Send test** in **Site Settings → Security → Email** to see what goes wrong. Check your spam folder, and for Gmail make sure you use an app password.

??? question "Deleted files are still in my S3 bucket."
    Files in the trash stay until they are deleted for good, and a copy of the file may still use the object. Otherwise check the server log for `Could not delete` or `Could not list`: the access key needs permission for both. Buckets that keep old versions need a lifecycle rule. See [Object storage](self-hosting/scaling.md#object-storage).

??? question "How do I back up?"
    Copy the data folder, or dump your database. See [Updates and backups](self-hosting/updates-and-backups.md).

## About the project

??? question "Is Typserif made by the Typst team?"
    No. Typserif is a community project and is not affiliated with, endorsed by, or supported by the official Typst project. Please report problems on the [Typserif issue tracker](https://github.com/SirBlobby/TypstDrive/issues). See [About and disclaimer](about.md).

??? question "Where can I ask questions or talk to other users?"
    Join the [Typserif Discord](https://discord.gg/gRsKdTYj7A). Report bugs on the [Typserif issue tracker](https://github.com/SirBlobby/TypstDrive/issues).

??? question "Is it free?"
    Yes. Typserif is open source under the Apache License 2.0.
