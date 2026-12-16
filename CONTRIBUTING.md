# Contributing to Beamstream

Thanks for helping! There are two ways to contribute.

## Share an extension

The easiest way, and no Rust needed.

1. Write your extension following [docs/extensions.md](docs/extensions.md), and try it installed
   in `~/Library/Application Support/Beamstream/extensions/`.
2. Copy its folder into [`extensions/`](extensions). The folder name is the extension's id: short,
   lowercase, with dashes (`github-repos`).
3. Add a `README.md` in the folder: what it does, its keyword, what ↩ and ⌘↩ do, and what it needs
   installed (`gh`, `python3`…).
4. Add a row to the table in [extensions/README.md](extensions/README.md).
5. Open a pull request.

An extension is accepted when:

- it works on a fresh macOS with only what its README lists;
- it prints valid JSON for an empty query and for odd input (quotes, emoji, `$HOME`);
- it answers in well under a second for searches, caching anything slow;
- it sends what you type nowhere its README doesn't mention, and keeps no password or token in its
  code (read secrets from the keychain or an environment variable, and document it).

## Change Beamstream itself

Requires macOS 13 or later and a stable Rust toolchain.

```sh
cargo build
cargo test
cargo run -- --screenshot /tmp/root.png --query "time"   # renders a view to a PNG
scripts/bundle.sh --install                              # signed app in ~/Applications
```

Before opening a pull request:

- `cargo build` shows no warnings and `cargo test` passes;
- new logic comes with tests, in the same file as the code;
- the feature looks right in a screenshot (`--view` takes root, clipboard, cases, settings,
  preferences, files, snippets, emoji, processes, ai, `extension:<folder>` or `welcome:<1-3>`);
- the README lists any new feature, permission or file.

### How the code is organized

Each feature has its own folder in `src/features/`, with its logic in `mod.rs` and model files and
its drawing in `view.rs`. Views only read data and return the clicked row: they never change state
or call the OS. `src/app/` ties the features together (state, keyboard, side effects),
`src/platform/` holds all the macOS calls, and `src/ui/` the shared widgets and theme.
[CLAUDE.md](CLAUDE.md) goes into more detail.

### Style

- Plain names over abbreviations; comments say why, not what, in full sentences.
- User-facing text is short, in sentence case, without exclamation marks.
- One feature per pull request, with a commit message saying what changed for the user.

## Reporting a bug

Open an issue with your macOS version, what you typed or pressed, what you expected and what
happened. A screenshot helps.
