# Beamstream

A keyboard launcher for macOS, written in Rust with [egui](https://github.com/emilk/egui).
It runs in the background, with no Dock icon, and opens with a global hotkey.

## Features

- **Applications**: type part of an app's name to find it (`code`, `vsc`, `calc`); ↩ opens it,
  ⌘↩ shows it in Finder. Localized names and file names both match, and the apps you open most
  come first. Apps are found in /Applications, /System/Applications and ~/Applications.
- **Clipboard history**: keeps what you copy, with a search and a detail panel.
  You can pin items, delete them, and paste an item into the app in front.
  Copies that apps mark as private or temporary are skipped.
- **Change Case**: converts the selected text in any app (UPPER, lower, Title, camelCase, snake_case…).
- **Calculator**: type arithmetic in the search field (`12*7`, `200 * 15%`, `sqrt(2)/2`, `2pi`) and
  the answer shows first; ↩ copies it, ⌘↩ pastes it. A comma also works as the decimal separator.

## Build

```sh
cargo build --release
./target/release/beamstream
```

Requires macOS and a recent stable Rust toolchain.

## Code layout

```
src/
├── main.rs        window options and startup
├── app/           ties everything together: UI state, routing, keyboard, side effects
├── features/      one folder per feature: logic in mod.rs and model files, drawing in view.rs
│   ├── launcher/      root search and commands
│   ├── apps/          installed applications: scan, ranked search, icons
│   ├── clipboard/     history, settings, JSON store, pasteboard watcher
│   ├── change_case/
│   └── calculator/
├── ui/            shared display pieces: theme, list widgets, header and footer
├── platform/      macOS glue: pasteboard, Accessibility, hotkeys, menu bar icon
├── storage.rs     JSON files in Application Support
└── text.rs        search matching and one-line previews
```

Views only read data and return the clicked row; they never change state or call the OS.
`cargo run -- --screenshot out.png --view clipboard --query text` renders a view to a PNG (root,
clipboard, cases, settings), with the search field filled in, using sample content and without
touching the saved history.

## Permissions

- **Accessibility** (System Settings › Privacy & Security › Accessibility): needed to read the
  selected text and to paste into other apps.
- **⌘Space**: this shortcut belongs to Spotlight by default. Turn off Spotlight's shortcut
  (System Settings › Keyboard › Keyboard Shortcuts › Spotlight) to use it with Beamstream.
  ⌥Space works as a backup.

## Data

The clipboard history, settings and app launch counts are stored as JSON in
`~/Library/Application Support/Beamstream/`.

## License

[MIT](LICENSE)
