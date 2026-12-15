#!/bin/sh
# Installs extensions from this repository's extensions/ folder: scripts/install-extension.sh world-clock uuid
set -eu

cd "$(dirname "$0")/.."
DEST="$HOME/Library/Application Support/Beamstream/extensions"

if [ $# -eq 0 ]; then
    echo "Usage: $0 <extension>...   (one of: $(ls -d extensions/*/ | xargs -n1 basename | tr '\n' ' '))"
    exit 1
fi
mkdir -p "$DEST"
for name in "$@"; do
    if [ ! -f "extensions/$name/extension.json" ]; then
        echo "No extension named $name in extensions/"
        exit 1
    fi
    rm -rf "$DEST/$name"
    cp -R "extensions/$name" "$DEST/$name"
    echo "Installed $name; it shows up the next time Beamstream opens."
done
