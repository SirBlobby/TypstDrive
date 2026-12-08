# Homepage

Open **Site settings → Homepage** to replace the page at your server's address with your own.

## Turning it on

- **Use a custom homepage**: when this is off, visitors go straight to sign in, and signed-in people to their drive.
- **Signed-in visitors**: send people who are already signed in to **Their drive**, or show them **The homepage** too.

Choose **Use starter page** for a ready-made page in Typserif's style: a top bar, a welcome section with the logo and a picture of a document being edited together, twelve things Typserif can do, how it works, a Typst example and a LaTeX example with their results, plotting data into a chart, who it is for, what it works with, links to the documentation and the source code, and a sign-in panel. You can read the [starter page's HTML](https://github.com/SirBlobby/Typserif/blob/main/src/lib/ts/site/homepage.ts) on GitHub. The numbers and package lists in the table below are still there to add yourself. Change it from there. The preview updates as you type. Choose **Save homepage** to publish it.

## HTML and CSS

Write normal HTML, and put your CSS in a `<style>` element. The page is shown in its own space, so its CSS does not change the rest of Typserif.

### Typserif styles

The page starts with Typserif's own look: its font, and colors that follow the server's theme, your accent color and dark mode. Use these classes to make the page look like the rest of Typserif:

| Class | What it is |
|---|---|
| `ts-page` | A centered column, as wide as the drive |
| `ts-section` | Space above and below a part of the page |
| `ts-nav`, `ts-brand` | A top bar like Typserif's, and the logo and name in it |
| `ts-logo-light`, `ts-logo-dark` | Shown only in light mode or only in dark mode, for example two `img` tags with `data.site.logo_url` and `data.site.dark_logo_url` |
| `ts-button` with `ts-button-primary`, `ts-button-secondary` or `ts-button-ghost` | Buttons like Typserif's |
| `ts-actions` | A row of buttons |
| `ts-card` | A bordered box like a drive card |
| `ts-badge` | A small label in the accent color |
| `ts-icon` | A square for an icon at the top of a card |
| `ts-grid` | Cards in columns that wrap on small screens |
| `ts-split` | Two columns, one on small screens |
| `ts-stats`, `ts-stat` | A row of big numbers with labels |
| `ts-muted`, `ts-small` | Quieter and smaller text |
| `ts-hide-small` | Hidden on phones, such as the text next to an icon in the top bar |
| `ts-footer` | A footer bar |

In your own CSS, use Typserif's colors so the page follows the theme: `var(--color-accent)`, `var(--color-accent-soft)`, `var(--color-ink)`, `var(--color-ink-muted)`, `var(--color-line)`, `var(--color-surface)`, `var(--color-surface-muted)` and `var(--color-surface-sunken)`.

For safety, scripts are removed, and so are event attributes such as `onclick`, `javascript:` links, frames, forms and `<link>` and `<meta>` elements. Images from any `https://` address work.

## Templating

Put values in with double braces:

```html
<h1>{{data.site.name}}</h1>
<p>{{data.stats.users}} people write here.</p>
```

Values are always shown as text, so they cannot add HTML. A value that does not exist shows nothing.

Conditions:

```html
{{#if data.site.registration_open}}
  <a href="{{data.site.register_url}}">Create an account</a>
{{else}}
  <p>Ask an administrator for an account.</p>
{{/if}}
```

`{{#unless ...}}` is the opposite of `{{#if ...}}`. An empty list counts as false.

Lists:

```html
<ul>
  {{#each data.stats.recent_packages}}
    <li>{{@index}}. <code>{{this.import}}</code> {{this.description}}</li>
  {{/each}}
</ul>
```

Inside `{{#each}}`, `{{this.name}}` or just `{{name}}` is a field of the current item, and `{{@index}}` counts from 0.

If a block is not closed or closed in the wrong place, the editor shows the problem and the page cannot be saved.

## Available data

The editor lists every value with what it holds right now.

| Value | What it holds |
|---|---|
| `data.site.name`, `data.site.tagline`, `data.site.login_message` | From **Branding** |
| `data.site.logo_url` | The address of your light mode logo from **Branding**, or of Typserif's dark logo when you have not uploaded one |
| `data.site.dark_logo_url` | The address of your dark mode logo, or your light mode logo, or Typserif's white logo |
| `data.site.custom_logo` | Whether you uploaded your own logo |
| `data.site.registration_open` | Whether people can create accounts |
| `data.site.version` | The server's version |
| `data.site.sign_in_url`, `data.site.register_url` | Addresses of the sign-in and sign-up pages |
| `data.stats.users`, `data.stats.teams` | Number of people and teams |
| `data.stats.documents`, `data.stats.projects` | Number of documents and projects |
| `data.stats.packages` | Number of public packages |
| `data.stats.recent_packages` | The 12 newest public packages, each with `name`, `namespace`, `import` and `description` |

The numbers are updated at most once a minute. Changing the homepage is recorded in the [audit log](security.md#audit-log).
