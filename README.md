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
  Pasting the result leaves your clipboard as it was.
- **Calculator**: type arithmetic in the search field (`12*7`, `200 * 15%`, `sqrt(2)/2`, `2pi`) and
  the answer shows first; ↩ copies it, ⌘↩ pastes it without touching the clipboard. A comma also works as the decimal separator.

## Build

```sh
cargo build --release
./target/release/beamstream
```

To use it every day, build the app bundle and install it in `~/Applications`:

```sh
scripts/bundle.sh --install
open ~/Applications/Beamstream.app
```

The bundle is signed with the first "Apple Development" identity in your keychain (or the one in
`BEAMSTREAM_SIGN_IDENTITY`), so the Accessibility permission survives rebuilds. Without one it is
signed ad-hoc and the permission has to be granted again after each build.

Requires macOS 13 or later and a recent stable Rust toolchain.

## Settings

Open **Beamstream Settings** from the launcher:

- **Launcher Hotkey**: press ↩, then type the new shortcut (it needs ⌘, ⌥ or ⌃). With the default
  ⌘Space, ⌥Space also works, as a backup while Spotlight still holds ⌘Space.
- **Launch at Login**: registers Beamstream.app as a login item. Only available from the bundle.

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
│   ├── calculator/
│   └── preferences/   launcher hotkey and launch at login
├── ui/            shared display pieces: theme, list widgets, header and footer
├── platform/      macOS glue: pasteboard, Accessibility, hotkeys, menu bar icon, login item
├── storage.rs     JSON files in Application Support
└── text.rs        search matching and one-line previews
```

Views only read data and return the clicked row; they never change state or call the OS.
`cargo run -- --screenshot out.png --view clipboard --query text` renders a view to a PNG (root,
clipboard, cases, settings, preferences), with the search field filled in, using sample content and without
touching the saved history.

## Permissions

- **Accessibility** (System Settings › Privacy & Security › Accessibility): needed to read the
  selected text and to paste into other apps.
- **⌘Space**: this shortcut belongs to Spotlight by default. Turn off Spotlight's shortcut
  (System Settings › Keyboard › Keyboard Shortcuts › Spotlight) to use it with Beamstream, or pick
  another hotkey in Beamstream Settings.

## Data

The clipboard history, settings, preferences and app launch counts are stored as JSON in
`~/Library/Application Support/Beamstream/`.

## License

[MIT](LICENSE)
