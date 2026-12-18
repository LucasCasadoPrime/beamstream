# Changelog

Versions follow [semantic versioning](https://semver.org); while below 1.0, a minor version may change
behavior. Releases: https://github.com/getbeamstream/beamstream/releases

## 0.1.2 — 2026-12-18

### Added
- Extension Store: type `store` to browse the extensions listed in github.com/getbeamstream/extensions,
  install or update one with ↩, move it to the Trash with ⌃X. The catalog is reviewed through pull
  requests, and each listing can pin the commit that was reviewed.
- Disable Keyboard: turns the keyboard off for 30 seconds to 5 minutes while you clean it, with a
  countdown and a Turn Back On button in the window and the menu bar menu. It comes back on by itself.
- Keep Awake: keeps the Mac awake for 30 minutes to 4 hours or until stopped (`caffeinate`), with a
  Stop Keeping Awake row and menu bar item while it runs.

### Security
- tray-icon 0.28, which drops a vulnerable glib (only ever built on Linux, never in the macOS app).

### Changed
- Updated serde, serde_json, ignore, dirs 7, core-graphics 0.25 and actions/checkout 7. Pasting and
  window layouts were checked live with core-graphics 0.25.

## 0.1.1 — 2026-12-16

### Fixed
- ↩ and ⌘↩ act on the rows on screen. Before, a list that changed in the background (processes
  re-sorted by CPU, a new copy in the history) could make them quit a different process or paste a
  different entry than the selected one.
- A clipboard history file that can't be read is kept aside as `history.json.broken-<date>` instead
  of being overwritten by the next copy.
- An extension whose command leaves a process running no longer stays stuck until Beamstream
  restarts: commands run in a process group that is stopped as a whole, and output is capped at 1 MB.
- Files are flushed to disk before replacing the previous version.

### Changed
- Exchange rates are fetched only when a currency conversion is typed, not at every opening.
- Claude and OpenAI model lists are checked at most every 15 minutes, and right after a key is saved.
- Release notes give the commit, the SHA-256 and the signing team; tags are annotated; a release
  build refuses uncommitted changes and runs the tests first.

### Added
- Continuous integration: every push and pull request is built (warnings as errors) and tested.
- SECURITY.md, Dependabot updates, a network and verification section in the README, and a roadmap.

## 0.1.0 — 2026-12-16

First release.

- Apps, files (own index), clipboard history, snippets with variables, calculator, unit and currency
  conversions, web search keywords, window layouts with global shortcuts, emoji and symbols,
  processes, system commands, change case.
- AI: questions with follow-ups and actions on the selected text, with Ollama on the Mac, or Claude
  and OpenAI with an API key kept in the keychain.
- Script extensions in any language.
- First-launch welcome tour, Homebrew cask, signed and notarized universal app.
