# Packages

A package is a reusable piece of Typst, such as a letter template or a set of helper functions, that other people can pull into their own documents with one line. Typserif has its own package library for everyone on your server.

![The packages page](../assets/previews/packages.png)

## Using a package

Open **Packages** in the drive sidebar to browse what is available, or search by package name, namespace or description. Each package shows its description, author, latest version and an import line. Copy the line into your document:

```typst
#import "@ana/my-letter:0.1.0": letter
```

The first part is the namespace of the person or team who published the package, always in lowercase. Two people can publish packages with the same name.

Packages published before namespaces were added can still be imported as `@typstdrive/my-letter:0.1.0`, so existing documents keep working.

Expand **Versions** to use an older version.

Packages from the public [Typst Universe](https://typst.app/universe/) work too, with the usual `@preview` name.

## Publishing a package

Any Typst [project](projects.md) can be published as a package. LaTeX projects, whose entry point is a `.tex` file, cannot.

1. Fill in the project's `typst.toml` with a name, version and entry point. A new project's `entrypoint` is `main.typ`; point it to the file that holds your functions, such as `lib.typ`.
2. Choose **Publish as Package** from the project's **File** menu, or the package button in the header. The window shows the namespace it will be published under.
3. If you belong to team spaces, pick under **Publish under** whether the package goes into your own namespace or a team's. It starts on the project's owner: you for your own projects, the team for a team's project. Teams where you are a viewer are not listed.
4. Pick **Public** so everyone on the server can use it, or **Private** to choose who can.

Each published version is final and cannot be changed. To make changes, raise the version number in `typst.toml` and publish again.

### Your namespace

Your namespace comes from your username. It is written in lowercase, with spaces, dots and other symbols replaced by `-`, so `Ana B. Smith` becomes `@ana-b-smith`. If that is not free, a number is added.

It is fixed the first time you publish. Changing your username later does not change it, so imports keep working. Nobody else can take a username that matches it.

### A team's namespace

Every team space has its own namespace, which works like a username for the team. A new team gets one from its name, such as `@research-lab` for `Research Lab`. Team owners and admins can change it under **General** in the team settings until the team publishes its first package; after that it is fixed. It shares the list of names with usernames, so no person or other team can take it.

A package published under a team's namespace belongs to the team, wherever the project came from. Owners, admins and members can publish new versions of it from any project they own or that belongs to the team; viewers cannot.

A team's project published under your own namespace is your package, not the team's. The team cannot manage or delete it.

### Publishing a template

A template is a package that also appears under [New from template](templates.md). Its project holds the package's code and a folder that is copied for each new document:

```
typst.toml
lib.typ
template/main.typ
thumbnail.png
```

1. Add a `[template]` section to `typst.toml`:

    ```toml
    [package]
    name = "my-report"
    version = "0.1.0"
    entrypoint = "lib.typ"
    authors = ["Ana Smith"]
    license = "MIT"
    description = "A simple report"
    categories = ["report"]

    [template]
    path = "template"
    entrypoint = "main.typ"
    thumbnail = "thumbnail.png"
    ```

    `path` is the folder that is copied, and the template's `entrypoint` is the main file inside it. `thumbnail` is optional. `categories` sets the type filters it appears under.

2. Put the styling in `lib.typ`:

    ```typst
    #let report(title: "", author: "", body) = {
      set page(paper: "a4")
      align(center)[
        #text(20pt, weight: "bold", title) \
        #author
      ]
      body
    }
    ```

3. Use it in `template/main.typ`, with your own namespace:

    ```typst
    #import "@ana/my-report:0.1.0": report

    #show: report.with(title: "My Report", author: "Your Name")

    = Introduction
    ```

    The import shows an error until the package is published.

4. Publish the project. Publishing stops with a message if the template's main file or thumbnail is missing.

The template then appears on the **New** page under **This server**. Publish a higher version to update it; the **New** page always offers the newest one.

## Private packages

Use the lock button on a package card to open **Access**. There you can switch between public and private and, for a private package, add:

- **People**, by email. They can see and import the package.
- **Team spaces** you belong to. Every member, and every project in that team, can import it.

Packages published under a team's namespace belong to the team. See [A team's namespace](#a-teams-namespace).

## Deleting a package

The owner of a package, and administrators, can delete it along with all of its versions. For a team's package, open the team first; owners, admins and members can delete it. Documents that import it will stop compiling, so check first.

Your administrator may limit who can publish, how big packages can be and how many versions they keep. See [Packages for administrators](../admin/packages.md).
