#!/bin/sh
# Beamstream runs this with what is typed as $1, and shows the JSON it prints.
# ↩ runs "action", ⌘↩ runs "alt". See docs/extensions.md.

name=${1:-world}
# Escape backslashes and quotes so the text is valid inside JSON strings.
name=$(printf '%s' "$name" | sed 's/\\/\\\\/g; s/"/\\"/g')

cat <<JSON
{
  "items": [
    {
      "title": "Hello, $name!",
      "subtitle": "↩ copies the greeting, ⌘↩ opens the extension docs",
      "icon": "👋",
      "action": { "type": "copy", "text": "Hello, $name!", "label": "Copy Greeting" },
      "alt": { "type": "open", "target": "https://github.com/LucasCasadoPrime/beamstream/blob/main/docs/extensions.md", "label": "Open Docs" }
    }
  ]
}
JSON
