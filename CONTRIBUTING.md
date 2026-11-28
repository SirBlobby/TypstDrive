# Contributing

The full guide is at https://sirblobby.github.io/TypstDrive/development/ (source: `mkdocs/docs/development.md`). Questions are welcome on the [TypstDrive Discord](https://discord.gg/gRsKdTYj7A).

- Branch from `dev` and open pull requests against `dev`.
- Let names and small functions explain what the code does. Comments are welcome when they explain why, describe a workaround, a security reason or a rule enforced elsewhere, or document a public function. Do not add comments that repeat the code, label obvious sections, or leave code commented out. See [Comments](https://sirblobby.github.io/TypstDrive/development/#comments).
- Do not use emojis in code or documentation. CI checks this.
- Write each commit message as one short subject line.
- Run `bun run check`, `bun run build`, `cargo test` and `cargo clippy` before opening a pull request.
