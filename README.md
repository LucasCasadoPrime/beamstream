# Beamstream

[![CI](https://github.com/getbeamstream/beamstream/actions/workflows/ci.yml/badge.svg)](https://github.com/getbeamstream/beamstream/actions/workflows/ci.yml)

A free, open source keyboard launcher for macOS, in the spirit of Raycast and Alfred, written in Rust
with [egui](https://github.com/emilk/egui). It runs in the background, with no Dock icon, and opens
with a global hotkey: apps, files, clipboard history, snippets, window layouts, a calculator,
conversions, emoji, AI and more, all from one search field.

**[Website](https://getbeamstream.github.io)** · **[Download the latest release](https://github.com/getbeamstream/beamstream/releases/latest)**
(signed and notarized, Apple Silicon and Intel, macOS 13 or later).

![Beamstream converting currencies, finding emoji, asking AI, then showing the clipboard history and an extension](docs/images/demo.gif)

| | |
|---|---|
| ![Converting 50 euros to dollars](docs/images/conversion.png) | ![The clipboard history with a detail panel](docs/images/clipboard.png) |
| **Calculator and conversions**, units and currencies | **Clipboard history**, searchable, with pins |
| ![An AI answer with code](docs/images/ai.png) | ![The World Clock extension](docs/images/extension.png) |
| **AI**, local with Ollama, or Claude and OpenAI | **Extensions**, small scripts in any language |

Beamstream is open source and extensible: anyone can add their own results and actions with an
[extension](#extensions), a small script in any language. Contributions are welcome, see
[CONTRIBUTING.md](CONTRIBUTING.md).

## Install

With [Homebrew](https://brew.sh):

```sh
brew install --cask getbeamstream/tap/beamstream
```

Or download **Beamstream.zip** from the [latest release](https://github.com/getbeamstream/beamstream/releases/latest),
unzip it and move **Beamstream.app** to Applications. It is signed and notarized by Apple, and runs on
Apple Silicon and Intel Macs with macOS 13 or later.

The first time, a short welcome tour explains what Beamstream does, sets up the hotkey and asks for
the Accessibility permission (to paste, read the selected text and arrange windows); **Welcome Tour**
in the search shows it again. It opens with ⌘Space, or
⌥Space while Spotlight still uses ⌘Space; see [Permissions](#permissions).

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
- **Conversions**: `10 km to mi`, `100 °F en °C`, `2 GiB in MB`, `3 jours en heures`, `50 € to usd`.
  Without a target, a unit goes to its usual counterpart (`10 km` gives miles, `100 eur` dollars).
  Lengths, weights, temperatures, volumes, areas, speeds, data sizes, durations and currencies
  (the European Central Bank's daily rates, fetched at most every 6 hours and kept for offline use).
- **Web search**: `g rust egui` searches Google, `gh beamstream` GitHub, `yt …` YouTube, `w` Wikipedia,
  `ddg` DuckDuckGo, `maps` Google Maps. Anything else typed can be searched on Google from the last row.
- **Files**: type part of a file or folder name; several words can also match the folders around it
  (`beam readme`). ↩ opens, ⌘↩ shows in Finder. **Search Files** lists more, and the recent files
  before anything is typed. Beamstream keeps its own index of your home folder (and iCloud Drive)
  instead of using Spotlight's: hidden files, `~/Library`, `node_modules`, build folders and whatever
  a `.gitignore` excludes are left out, and it is rebuilt in a few seconds when it is over 10 minutes old.
- **Window layouts**: halves, quarters, maximize, center and move to the next display, for the
  window in front. From the search (`left half`, `moitié gauche`, `centrer`) or with global
  shortcuts: ⌃⌥←/→/↑/↓ for halves, ⌃⌥U/I/J/K for quarters, ⌃⌥↩ to maximize, ⌃⌥C to center,
  ⌃⌥⌘← for the next display. The shortcuts can be turned off in Settings.
- **Snippets**: saved texts pasted in two keys, from the search or the **Snippets** view.
  ⌘N saves the clipboard as a snippet, ⌘S saves the selected clipboard history entry, ⌘E opens
  snippets.json to edit them by hand. `{date}`, `{time}`, `{datetime}` and `{clipboard}` are filled
  in when a snippet is pasted.
- **Emoji & Symbols**: `:fire` in the search, or any name in the **Emoji & Symbols** view; symbols
  (arrows, keys, quotes, math) also have French names (`flèche`, `coeur`). ↩ pastes, ⌘↩ copies.
- **Processes**: `quit slack` or `kill chrome` in the search, or the **Running Processes** view, with
  CPU and memory refreshed every 2 seconds. ↩ asks the app to quit, ⌘↩ force quits.
- **System commands**: Lock Screen, Sleep, Empty Trash (asks first), Toggle Dark Mode, Toggle Mute,
  Eject All Disks. Also found in French (`verrouiller`, `veille`, `corbeille`…).
- **Disable Keyboard**: turns the keyboard off while you clean it, for 30 seconds to 5 minutes, then
  back on by itself. The window shows the time left and a Turn Back On button (the mouse and trackpad
  still work), and so does the menu bar menu. Media, brightness and volume keys are off too; the
  power button and Touch ID are not, and a password field with Secure Input on may still get keys.
- **Keep Awake**: stops the Mac from sleeping for 30 minutes to 4 hours, or until stopped, with the
  `caffeinate` that comes with macOS. Type `awake` to see until when and stop it; it also ends when
  Beamstream quits.
- **AI**, with any model from [Ollama](https://ollama.com) on your Mac (nothing you type leaves it), or
  Claude and OpenAI models with your own API key.
  Type a question and press **Tab** (or `ai …`, or ↩ on **Ask**): the answer is written as it comes,
  and ↩ asks a follow-up in the same conversation. ⌘↩ pastes the answer into the app in front, ⌘C
  copies it. With text selected in any app, **Fix Spelling and Grammar**, **Translate**,
  **Summarize**, **Rewrite** and **Explain** work on it (`corriger`, `traduire`, `résumer` also find
  them), and ⌘↩ puts the result in place of the selection. **AI Chat** reopens the conversation.
  Needs Ollama with one chat model (`ollama pull gemma3`), or an API key; without them, the AI rows stay away.

## Extensions

An extension is a folder with an `extension.json` and a command in any language (shell, Python,
Node, Swift…). Beamstream runs the command with what you type and shows the results it prints as
JSON; ↩ and ⌘↩ open, copy, paste or run what the extension says.

**Extension Store**: type `store` in Beamstream to browse the extensions listed in
[getbeamstream/extensions](https://github.com/getbeamstream/extensions). ↩ installs one (↩ again
updates it), ⌃X moves it to the Trash, ⌘↩ shows its code on GitHub. Every extension there is
reviewed before it is listed; to add yours, open a pull request on that repository.

- [docs/extensions.md](docs/extensions.md): how to write one, in a few minutes.
- [extensions/](extensions): the examples (World Clock, UUID Generator, Hello World), also in the store.
- **Open Extensions Folder** in Beamstream shows where installed extensions live:
  `~/Library/Application Support/Beamstream/extensions/`.

Extensions run with your permissions and Beamstream's (Accessibility included): read one before installing it.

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

The bundle is signed with the first "Developer ID Application" identity in your keychain, else the
first "Apple Development" one (or the one in `BEAMSTREAM_SIGN_IDENTITY`), so the Accessibility
permission survives rebuilds. Without one it is
signed ad-hoc and the permission has to be granted again after each build.

Requires macOS 13 or later and a recent stable Rust toolchain.

### Publishing a release

`scripts/bundle.sh --release` builds a universal app (Apple Silicon and Intel), signs it with a
Developer ID Application certificate, has Apple notarize it and zips it as
`target/release/Beamstream-<version>.zip`, ready to attach to a GitHub release: it then opens on any
Mac without a Gatekeeper warning. It needs, once:

1. a **Developer ID Application** certificate (Apple Developer Program, account holder): Xcode ›
   Settings › Accounts › Manage Certificates › + › Developer ID Application;
2. notarization credentials, with an app-specific password from account.apple.com:
   `xcrun notarytool store-credentials beamstream --apple-id <Apple ID> --team-id <Team ID>`.

Then `scripts/publish-release.sh` tags the version from Cargo.toml, uploads the zip to a draft, runs
the **Publish release** workflow (`.github/workflows/publish-release.yml`), which publishes it as
`Beamstream.zip` under github-actions, and updates `version` and `sha256` in `Casks/beamstream.rb`
of [homebrew-tap](https://github.com/getbeamstream/homebrew-tap), so `brew upgrade` finds it.

## Settings

Open **Beamstream Settings** from the launcher:

- **Launcher Hotkey**: press ↩, then type the new shortcut (it needs ⌘, ⌥ or ⌃). With the default
  ⌘Space, ⌥Space also works, as a backup while Spotlight still holds ⌘Space.
- **Launch at Login**: registers Beamstream.app as a login item. Only available from the bundle.
- **Window Shortcuts**: turns the ⌃⌥ window shortcuts on or off.
- **AI**: every model that can answer (Ollama's, then Claude's and OpenAI's); ↩ picks the one that
  answers. Without Ollama, the row opens it (or its download page). **Claude API Key** and **OpenAI API
  Key** take a key from console.anthropic.com or platform.openai.com, kept in the macOS keychain
  (empty removes it). Claude Pro and ChatGPT Plus subscriptions don't include API access: an API key
  is billed by use. `ai.ollama_url` in preferences.json points to another Ollama.
- **Web Search**: ↩ on an engine, type its new keyword, ↩ again. To add or remove engines, choose
  **Add or Remove Search Engines** and edit `search_engines` in preferences.json; each has a
  `keyword`, a `name` and a `url` where `{query}` stands for the search terms (without `{query}`,
  it is a quick link). Changes are picked up the next time Beamstream opens.

## Code layout

```
src/
├── main.rs        window options and startup
├── app/           ties everything together: UI state, routing, keyboard, side effects
├── features/      one folder per feature: logic in mod.rs and model files, drawing in view.rs
│   ├── launcher/      root search and commands
│   ├── apps/          installed applications: scan, ranked search, icons
│   ├── files/         file index of the home folder and its ranked search
│   ├── web/           search engines, keywords and search addresses
│   ├── convert/       units, currencies and exchange rates
│   ├── system/        lock, sleep, Trash, dark mode, mute, eject
│   ├── windows/       window layouts and their shortcuts
│   ├── snippets/      saved texts and their variables
│   ├── emoji/         emoji and symbol search
│   ├── processes/     running apps and processes
│   ├── extensions/    extension.json, the result protocol and the command runner
│   ├── store/         the Extension Store: catalog from GitHub, installing and updating
│   ├── ai/            conversations, actions on the selection, providers (Ollama, Claude, OpenAI)
│   ├── welcome/       the first-launch tour
│   ├── clipboard/     history, settings, JSON store, pasteboard watcher
│   ├── change_case/
│   ├── calculator/
│   └── preferences/   launcher hotkey and launch at login
├── ui/            shared display pieces: theme, list widgets, header and footer
├── platform/      macOS glue: pasteboard, Accessibility, hotkeys, menu bar icon, login item, keychain, system actions, windows
├── storage.rs     JSON files in Application Support
└── text.rs        search matching and one-line previews
extensions/        community extensions, one folder each
docs/              the extension format, the roadmap, images
```

Views only read data and return the clicked row; they never change state or call the OS.
`cargo run -- --screenshot out.png --view clipboard --query text` renders a view to a PNG (root,
clipboard, cases, settings, preferences, files, snippets, emoji, processes, ai, store, keyboard, awake, keyboard-off, `extension:<folder>`, `welcome:<1-3>`), with the search field filled in, using sample content and without
touching the saved history.

## Permissions

- **Accessibility** (System Settings › Privacy & Security › Accessibility): needed to read the
  selected text, to paste into other apps, to lock the screen, to arrange windows and to turn the
  keyboard off (Disable Keyboard).
- **Files and folders**: macOS asks once for Desktop, Documents and Downloads the first time the
  file index is built.
- **Automation** (Privacy & Security › Automation): asked the first time Empty Trash, Eject All
  Disks or Toggle Dark Mode drives Finder or System Events.
- **⌘Space**: this shortcut belongs to Spotlight by default. Turn off Spotlight's shortcut
  (System Settings › Keyboard › Keyboard Shortcuts › Spotlight) to use it with Beamstream, or pick
  another hotkey in Beamstream Settings.

## Data

The clipboard history, settings, preferences, snippets, app launch counts and exchange rates are stored as JSON in
`~/Library/Application Support/Beamstream/`, readable by your user account like any of your files. The
clipboard history is plain text: copies that apps mark as private or temporary (password managers do)
are never recorded, and **Clipboard Settings** sets how long entries are kept. A history file that
can't be read is kept aside as `history.json.broken-<date>` rather than overwritten. AI conversations
are kept in memory only. With Ollama they
stay on this Mac (`localhost:11434`); with a Claude or OpenAI model they are sent to Anthropic or OpenAI.
API keys are kept in the keychain, never in a file.

## Network

Beamstream has no telemetry, no account and no update check. It connects only to:

- **api.frankfurter.dev**, for the European Central Bank's exchange rates, when you type a currency
  conversion and the saved rates are over 6 hours old. Nothing is fetched if you never convert money.
- **Ollama at localhost:11434**, on your own Mac, to list its models and answer AI questions.
- **api.anthropic.com** and **api.openai.com**, only if you saved an API key for them: to list their
  models (at most every 15 minutes) and to answer the questions you send to their models.
- **raw.githubusercontent.com**, for the Extension Store's catalog, when you open the store (at most
  every 10 minutes), and **codeload.github.com** to download an extension when you install or update it.
- **Extensions** you install, which are scripts and can connect wherever they are written to.

Web searches and links open in your browser; Beamstream itself sends nothing for them.

## Verify the download

Releases are built from a tagged commit, signed with an Apple Developer ID and notarized by Apple.
Each release's notes give the commit, the SHA-256 of `Beamstream.zip` and the team ID, **5VHUR4X2HV**.

```sh
shasum -a 256 ~/Downloads/Beamstream.zip                 # same as in the release notes
spctl -a -vv /Applications/Beamstream.app                # source=Notarized Developer ID, (5VHUR4X2HV)
codesign -dv /Applications/Beamstream.app 2>&1 | grep TeamIdentifier
```

Building from source (see [Build](#build)) gives the same code without the signature.

## Contributing

Share an extension, fix a bug or add a feature: [CONTRIBUTING.md](CONTRIBUTING.md) explains how, and
[docs/ROADMAP.md](docs/ROADMAP.md) lists what comes next. [CLAUDE.md](CLAUDE.md) describes the code's
rules for Claude Code and other contributors. Changes are in [CHANGELOG.md](CHANGELOG.md); security
reports go through [SECURITY.md](SECURITY.md).

## License

[MIT](LICENSE)
