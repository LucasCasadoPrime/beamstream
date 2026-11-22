# Beamstream

A keyboard launcher for macOS, written in Rust with [egui](https://github.com/emilk/egui).
It runs in the background, with no Dock icon, and opens with a global hotkey.

## Features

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

## Permissions

- **Accessibility** (System Settings › Privacy & Security › Accessibility): needed to read the
  selected text and to paste into other apps.
- **⌘Space**: this shortcut belongs to Spotlight by default. Turn off Spotlight's shortcut
  (System Settings › Keyboard › Keyboard Shortcuts › Spotlight) to use it with Beamstream.
  ⌥Space works as a backup.

## Data

The clipboard history is stored as JSON in `~/Library/Application Support/Beamstream/`.

## License

[MIT](LICENSE)
