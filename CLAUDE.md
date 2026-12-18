# CLAUDE.md

Guidance for Claude Code (and anyone else) working in this repository.

Beamstream is a keyboard launcher for macOS in Rust with egui (eframe 0.32). It runs in the
background with no Dock icon and opens with a global hotkey. Users extend it with script
extensions (`extensions/`, `docs/extensions.md`).

## Commands

```sh
cargo build                      # must finish with no warnings
cargo test                       # unit tests live next to the code, in the same file
cargo run -- --screenshot out.png --view root --query "time"
scripts/bundle.sh [--install]    # signed Beamstream.app; --install copies it to ~/Applications
scripts/bundle.sh --release      # universal, Developer ID signed, notarized zip for a GitHub release
scripts/publish-release.sh       # tag, publish that zip through the Publish release workflow, update the cask
scripts/install-extension.sh <name>
```

If `cargo` is not found, it is in `~/.cargo/bin`. There is no clippy or rustfmt config; match the
surrounding formatting (lines up to about 120 characters).

## Checking a change

Unit-test the logic, then look at the result: `--screenshot <png>` renders 120 frames with sample
content (clipboard history, files, snippets) and exits, without touching saved data. `--view` takes
`root`, `clipboard`, `cases`, `settings`, `preferences`, `files`, `snippets`, `emoji`, `processes`, `ai`, `store`, `keyboard`, `awake`, `keyboard-off`,
`extension:<folder>` (screenshot runs load extensions from the repository's `extensions/`) or
`welcome:<1-3>` (a page of the first-launch tour);
`--query` fills the search field. Read the PNG to check it.

Things screenshots can't show (hotkeys, pasting, Accessibility, login items, moving windows) need
the installed app: `scripts/bundle.sh --install`, then say what was not verified.

## Layout

```
src/
├── main.rs        window options, --screenshot arguments
├── app/           the glue: UI state, routing, keyboard, side effects (one file per area)
│   ├── mod.rs         App: views, items, activate(), handle_keys(), draw(), status(), shortcuts()
│   ├── effects.rs     hiding, opening, clipboard writes, pasting, system commands, windows, processes
│   ├── shared.rs      state shared with background threads (Mutex fields on Shared)
│   ├── prompt.rs      the search field taking an answer (keyword, snippet name)
│   └── …              preferences.rs, snippets.rs, extensions.rs, keys.rs, demo.rs, screenshot.rs
├── features/      one folder per feature: logic in mod.rs and model files, drawing in view.rs
├── platform/      every macOS call: pasteboard, Accessibility, hotkeys, tray, windows, login item
├── ui/            theme, list widgets, header and footer
├── storage.rs     JSON files in ~/Library/Application Support/Beamstream/
└── text.rs        accent-insensitive matching, one-line previews
```

## Rules

- **Views are pure.** A `view.rs` only reads data and returns the clicked index. It never changes
  state, locks a mutex it was not handed, or calls the OS. Actions go through `app/`.
- **Logic is testable without macOS.** Feature modules hold plain data and functions; anything that
  needs AppKit, Accessibility or a process lives in `platform/` behind `#[cfg(target_os = "macos")]`.
- **The root search is assembled in `features/launcher/mod.rs`** (`items()` takes `Sources`), and
  drawn by `features/launcher/view.rs`. A new kind of result is a `RootItem` variant plus a section,
  a row and shortcuts there, and its action in `App::activate`.
- **Slow work runs off the main thread** (file index, exchange rates, processes, extensions) and
  writes into `Shared`, then calls `ctx.request_repaint()`. Lists are computed several times per
  frame, so searches over big data cache their last answer (see `files::Index::search`).
- **AppKit objects that are main-thread-only** (`NSScreen`, showing the window) are reached through
  `platform::on_main`.
- **Our own clipboard writes**: a temporary write (pasting, then restoring) is registered with
  `Shared::ignore_change` so the history skips it; a write the user asked for sets `own_change`.
- **Saved files** go through `storage::read`/`write` (atomic). Hand-editable files (preferences,
  snippets) are reread when the launcher opens; a file that fails to parse keeps the previous data
  and says so in the footer.

## Adding a feature

1. `src/features/<name>/mod.rs` (logic, with tests) and `view.rs` (rows, shortcuts), declared in
   `src/features/mod.rs`.
2. If it has a list of its own: a `View` variant in `app/mod.rs` (`from_arg`, `hint`, item count,
   `activate`, `draw`, `status`, `shortcuts`) and a `Command` in the launcher to open it.
3. macOS calls in `src/platform/`; side effects in `app/effects.rs` or an `app/<name>.rs`.
4. A screenshot of each new screen, and the README (features, code layout, permissions, data).

## Extensions

`features/extensions/`: `manifest.rs` reads `extension.json`, `protocol.rs` parses the JSON results
and actions, `runner.rs` runs commands (one at a time per extension, newest query next, 5-second
timeout, query passed as `"$@"`, never interpolated). `docs/extensions.md` is the public contract:
keep it in step with `protocol.rs` and `manifest.rs`, and add a field rather than change one.

## Changes, releases and the roadmap

- A user-visible change gets a line in `CHANGELOG.md` under "Unreleased"; a release turns that into
  its version. Versions only go up.
- A new network connection, stored file or permission is added to the README's Network, Data or
  Permissions section in the same change.
- `docs/ROADMAP.md` lists what is planned; remove an item when it ships.

## Style

- Comments explain why, in full sentences; doc comments on every public item and module.
- Plain, descriptive names; no abbreviations beyond the usual (`ctx`, `id`).
- UI text is English, short, sentence case for subtitles and messages, Title Case for row titles
  and commands, no exclamation marks.
- Match the code around you; don't reformat lines you didn't change.

## Signing and permissions

`scripts/bundle.sh` signs with the first "Developer ID Application" identity, else the first
"Apple Development" one (or `BEAMSTREAM_SIGN_IDENTITY`), so macOS keeps Accessibility, Automation and
Files and Folders grants across rebuilds; an ad-hoc signature loses them on each build.
`NSAppleEventsUsageDescription` in the generated Info.plist is required for driving Finder and
System Events, and so is the `com.apple.security.automation.apple-events` entitlement
(`scripts/Beamstream.entitlements`) once the hardened runtime is on for Developer ID signatures.
