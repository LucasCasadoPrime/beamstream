#!/bin/sh
# Builds Beamstream.app, signs it, and with --install copies it to ~/Applications.
#
# Signing with a real identity keeps the Accessibility permission across rebuilds: macOS ties it
# to the signature, and an ad-hoc one changes with every build. The first "Apple Development"
# identity in the keychain is used; set BEAMSTREAM_SIGN_IDENTITY to choose another, or "-" for ad-hoc.
set -eu

cd "$(dirname "$0")/.."
NAME=Beamstream
BUNDLE_ID=io.github.lucascasadoprime.beamstream
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
APP="target/release/$NAME.app"

cargo build --release

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/beamstream "$APP/Contents/MacOS/beamstream"
cat > "$APP/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>$NAME</string>
    <key>CFBundleDisplayName</key><string>$NAME</string>
    <key>CFBundleIdentifier</key><string>$BUNDLE_ID</string>
    <key>CFBundleExecutable</key><string>beamstream</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleVersion</key><string>$VERSION</string>
    <key>CFBundleShortVersionString</key><string>$VERSION</string>
    <key>LSMinimumSystemVersion</key><string>13.0</string>
    <key>LSUIElement</key><true/>
    <key>NSHighResolutionCapable</key><true/>
    <key>NSAppleEventsUsageDescription</key><string>Beamstream asks Finder and System Events to empty the Trash, eject disks and switch dark mode.</string>
</dict>
</plist>
EOF

IDENTITY=${BEAMSTREAM_SIGN_IDENTITY:-$(security find-identity -v -p codesigning | sed -n 's/.*"\(Apple Development: [^"]*\)".*/\1/p' | head -n 1)}
if [ -z "$IDENTITY" ]; then
    echo "No Apple Development identity found: signing ad-hoc (Accessibility must be granted again after each build)."
    IDENTITY=-
fi
codesign --force --sign "$IDENTITY" --identifier "$BUNDLE_ID" "$APP"
codesign --verify --strict "$APP"
echo "Built $APP (signed with: $IDENTITY)"

if [ "${1:-}" = "--install" ]; then
    mkdir -p "$HOME/Applications"
    pkill -x beamstream 2>/dev/null || true
    rm -rf "$HOME/Applications/$NAME.app"
    cp -R "$APP" "$HOME/Applications/"
    echo "Installed to ~/Applications/$NAME.app"
fi
