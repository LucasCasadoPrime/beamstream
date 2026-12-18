# Roadmap

What comes next, from two reviews of the project (open source readiness and architecture) made at
0.1.0. The critical and urgent findings are fixed already (see CHANGELOG.md, "Unreleased"); this is
the rest, most worthwhile first. Contributions are welcome on any of it: say which one in an issue
before starting.

## Next

- **Accessibility for VoiceOver.** Turn on egui's `accesskit` feature and check that rows, the search
  field and the footer are read out.
- **Paste on any keyboard layout.** ⌘V and ⌘C are sent as US key codes; resolve the key for "v" and
  "c" from the current layout (`UCKeyTranslate`) so Dvorak, Bépo and others work.
- **Open first, read the selection after.** The hotkey reads the selected text through Accessibility
  before showing the window, which waits on slow apps; show at once and read it in the background.
- **The ⌘C fallback and the history.** When the selection is read with a simulated ⌘C, register the
  change to ignore atomically with reading the change count, so it never lands in the history.
- **Clipboard history limits.** Cap the number of entries (pinned ones aside), write the file after a
  short delay on a background thread instead of on every copy under the lock, and filter without
  copying every entry's text on each frame.
- **A broken preferences.json or snippets.json at launch** is replaced by the defaults and then
  overwritten; set it aside like the history file.
- **Background work that fails.** A panic in a background thread poisons its mutex and can leave a
  "fetching" flag set forever; recover the lock and reset the flag, and say so in the footer.
- **One list per frame.** Compute the current view's rows once per frame (an enum of row lists) and
  drive keys, drawing and the footer from it, which also shrinks the seven matches in `app/mod.rs`.
- **Shorter lock scope.** The root search holds five locks for the whole search, including a scan of
  the file index; copy what it needs, or search the index outside the lock.
- **Memory.** Load fonts per glyph range instead of the whole of Arial Unicode, and evict icon and
  emoji textures that haven't been drawn for a while.
- **Extension targets starting with "-"** are read as options by `open`; pass `--` first.
- **Quit cleanly** instead of `std::process::exit(0)`, so pending writes finish.
- **Stopping an AI answer** waits for the next line of the stream; end curl at once instead.
- **Tests for the app itself**: a headless egui context (or egui_kittest) driving keys through a
  few flows (search, activate, prompts), and clippy in CI.

- **egui 0.38 and global-hotkey 0.11.** Both were tried at 0.1.1 and set aside. egui 0.38 compiles
  with a small port (eframe's `update` becomes `logic`, which also runs while the window is hidden,
  plus `ui`; `ctx.request_screenshot` replaces the screenshot event; `TextEdit::frame` takes a
  `Frame`; `Ui::id` is `scope_id`), but it needs a live test of showing, hiding and focus first.
  global-hotkey 0.11 refuses ⌘Space while Spotlight holds it, which shows "Could not register ⌘ Space"
  to everyone: register ⌥Space alone in that case, or explain it better, before moving to it.

## Open source and trust

- **Signing in CI with provenance.** Build, sign and notarize in GitHub Actions from a protected
  environment (certificate and notarytool key as secrets), with `actions/attest-build-provenance`,
  so a release no longer depends on one Mac and can be traced to its commit by anyone.
- **Immutable releases** and signed tags.
- **Extensions you can share.** Optional `version` and `protocol` fields in extension.json, so the
  Extension Store can say when an installed extension has an update and which Beamstream it needs,
  and a confirmation the first time an extension that is not from the store runs.
- **Contributors.** Issue and pull request templates (asking for the macOS and Beamstream versions),
  Discussions, a code of conduct, and a few `good first issue`s.
- **Measured numbers in the README**: memory and CPU when idle, time to open.
- **Funding** through GitHub Sponsors for the organization.
- **The official Homebrew cask**, once the project meets Homebrew's notability rules.

## Later

- **Spotlight for files.** `NSMetadataQuery` (or `mdfind` to start) is incremental, already allowed and
  costs nothing; keep the own index as a fallback for what Spotlight skips.
- **A native panel window** (non-activating NSPanel) if focus or VoiceOver still fall short after
  accesskit; egui stays for drawing unless that proves impossible.
- **Hold a stream in memory as it is shown**, without keeping the whole raw answer twice.
