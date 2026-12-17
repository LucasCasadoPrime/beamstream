# Writing a Beamstream extension

An extension adds its own results to Beamstream. It is a folder with two things:

- `extension.json`, which names it and says which command to run;
- that command: a script or program in any language.

Beamstream runs the command with what the user typed, and the command prints the results as JSON.
Nothing to compile, no SDK: if it runs in a terminal, it can be an extension.

## Try one in a minute

```sh
cp -R extensions/hello-world ~/Library/Application\ Support/Beamstream/extensions/
```

Open Beamstream and type `hello`: **Hello World** is in the list. ↩ opens it; type a name.
The installed extensions are reread each time Beamstream opens, so edits show up right away.
**Open Extensions Folder** in Beamstream shows that folder in Finder.

## extension.json

```json
{
  "name": "World Clock",
  "description": "The time in cities around the world",
  "keyword": "time",
  "icon": "🕐",
  "command": "./clock.sh"
}
```

| Field         | Required | Meaning |
|---------------|----------|---------|
| `name`        | yes      | Shown in the list and as the extension's section. |
| `command`     | yes      | Run by `/bin/sh` in the extension's folder: `./clock.sh`, `python3 main.py`, `node index.js`. |
| `description` | no       | Shown next to the name, and searched. |
| `keyword`     | no       | One word. Typing it then a space in the main search (`time tok`) shows the extension's results right there. |
| `icon`        | no       | An emoji or a short text. Defaults to 🧩. |

Without a keyword the extension is still found by its name; ↩ opens its own view, where every
keystroke runs it again.

## What the command receives

- **`$1`**: the text typed after the keyword, or in the extension's view. It can be empty.
  It is passed as an argument, never pasted into shell code, so any text is safe.
- **Working directory**: the extension's folder.
- **`BEAMSTREAM_EXTENSION_DIR`**: the same folder, as an environment variable.
- **`PATH`**: yours plus `/opt/homebrew/bin` and `/usr/local/bin`, so Homebrew tools are found.

The command is stopped after **5 seconds**, together with anything it started (it runs in a process
group of its own). Only the first megabyte of output is read. While it runs, Beamstream keeps showing
the previous results, and only the newest query typed meanwhile is run next, so a slow command never
piles up. A command that leaves a process running with its output still open is stopped too: start
background work with its output redirected (`… > /dev/null 2>&1 &`).

## What the command prints

JSON on standard output: an object with an `items` array, or the array alone.

```json
{
  "items": [
    {
      "title": "Tokyo",
      "subtitle": "02:33",
      "accessory": "Wed 16 Dec",
      "icon": "🇯🇵",
      "action": { "type": "copy", "text": "02:33", "label": "Copy Time" },
      "alt": { "type": "copy", "text": "Tokyo 02:33", "label": "Copy City and Time" }
    }
  ]
}
```

| Field       | Required | Meaning |
|-------------|----------|---------|
| `title`     | yes      | The row's main text. |
| `subtitle`  | no       | Dimmer text after the title. |
| `accessory` | no       | Text on the right of the row. |
| `icon`      | no       | An emoji or short text. Defaults to 🧩. |
| `action`    | no       | What ↩ does. |
| `alt`       | no       | What ⌘↩ does. |

Printing nothing shows no results. If the command exits with an error, the first line it printed on
standard error is shown in its view.

### Actions

Every action has a `type`, and may have a `label` shown in the footer instead of the default.

| `type`  | Fields              | What it does |
|---------|---------------------|--------------|
| `open`  | `target`            | Opens a web address, a file or a folder (`~/` works) with its default app. |
| `copy`  | `text`              | Puts the text on the clipboard. |
| `paste` | `text`              | Pastes the text into the app that was in front, then puts the clipboard back. |
| `run`   | `args` (an array)   | Runs the command again with these arguments instead of the query. The first line it prints is shown in the footer, and the results are read again. |

`run` is for extensions that change something: mark a task done, toggle a setting, call an API.
Tell those calls apart from searches by their first argument:

```sh
if [ "$1" = "--done" ]; then
    mark_done "$2"
    echo "Marked as done"
    exit 0
fi
```

## Tips

- Write the JSON with a real JSON library when your language has one (`json.dumps` in Python,
  `JSON.stringify` in Node). In shell, escape `\` and `"` in any text you print, as
  `extensions/hello-world/hello.sh` does.
- Keep it fast: the command runs on each keystroke. Cache slow lookups in a file in your folder.
- Test it in a terminal first: `./clock.sh tok | python3 -m json.tool`.
- Extensions run with your permissions **and Beamstream's**: a script it starts can use what you
  allowed Beamstream to do (Accessibility, so reading other apps and typing in them; Files and
  Folders; Automation). Only install extensions whose code you have read, or that come from this
  repository's `extensions/` folder, where every one is reviewed.

## Sharing an extension

Put your extension in a public GitHub repository, with a short `README.md` saying what it does and
what it needs installed (`gh`, `python3`…), then open a pull request on
[getbeamstream/extensions](https://github.com/getbeamstream/extensions) adding it to `index.json`.
Once it is reviewed and merged, it shows up in everyone's Extension Store (`store` in Beamstream),
which installs it in one key. That repository's README lists the fields; `ref` pins the commit that
was reviewed, so an update is a pull request changing it.

An extension can also live in this repository's [`extensions/`](../extensions) folder as an example;
see [CONTRIBUTING.md](../CONTRIBUTING.md).
