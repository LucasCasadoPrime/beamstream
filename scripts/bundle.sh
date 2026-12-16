#!/bin/sh
# Builds Beamstream.app and signs it.
#
#   scripts/bundle.sh             build and sign target/release/Beamstream.app
#   scripts/bundle.sh --install   the same, then copy it to ~/Applications
#   scripts/bundle.sh --release   a universal (Apple Silicon and Intel) app, signed with Developer ID,
#                                 notarized by Apple and zipped for a GitHub release
#
# Signing with a real identity keeps the Accessibility permission across rebuilds: macOS ties it
# to the signature, and an ad-hoc one changes with every build. The first "Developer ID Application"
# identity in the keychain is used, else the first "Apple Development" one; set
# BEAMSTREAM_SIGN_IDENTITY to choose another, or "-" for ad-hoc.
#
# --release needs a Developer ID Application certificate and notarization credentials saved once with
#   xcrun notarytool store-credentials beamstream --apple-id <Apple ID> --team-id <Team ID>
# (BEAMSTREAM_NOTARY_PROFILE names another profile).
set -eu

cd "$(dirname "$0")/.."
NAME=Beamstream
BUNDLE_ID=io.github.getbeamstream.beamstream
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
APP="target/release/$NAME.app"
MODE=${1:-}
NOTARY_PROFILE=${BEAMSTREAM_NOTARY_PROFILE:-beamstream}

identity() {
    security find-identity -v -p codesigning | sed -n "s/.*\"\($1: [^\"]*\)\".*/\1/p" | head -n 1
}

if [ -n "${BEAMSTREAM_SIGN_IDENTITY:-}" ]; then
    IDENTITY=$BEAMSTREAM_SIGN_IDENTITY
else
    IDENTITY=$(identity "Developer ID Application")
    [ -n "$IDENTITY" ] || IDENTITY=$(identity "Apple Development")
fi
if [ "$MODE" = "--release" ]; then
    case "$IDENTITY" in
        "Developer ID Application:"*) ;;
        *)
            echo "--release needs a Developer ID Application certificate in the keychain (found: ${IDENTITY:-none})."
            echo "Create one in Xcode › Settings › Accounts › Manage Certificates › + › Developer ID Application."
            exit 1
            ;;
    esac
fi
if [ -z "$IDENTITY" ]; then
    echo "No signing identity found: signing ad-hoc (Accessibility must be granted again after each build)."
    IDENTITY=-
fi

# A release is built from committed code that passes its tests, so it matches a commit on GitHub.
if [ "$MODE" = "--release" ]; then
    if [ -n "$(git status --porcelain)" ]; then
        echo "--release needs a clean working tree: commit or stash your changes first."
        exit 1
    fi
    cargo test --quiet
fi

# The executable: native for everyday builds, both architectures for a release.
if [ "$MODE" = "--release" ]; then
    for target in aarch64-apple-darwin x86_64-apple-darwin; do
        rustup target list --installed | grep -qx "$target" || rustup target add "$target"
        cargo build --release --target "$target"
    done
    BINARY=target/release/beamstream-universal
    lipo -create -output "$BINARY" \
        target/aarch64-apple-darwin/release/beamstream target/x86_64-apple-darwin/release/beamstream
else
    cargo build --release
    BINARY=target/release/beamstream
fi

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BINARY" "$APP/Contents/MacOS/beamstream"
# AppIcon.icns is made from assets/icon.svg (PNGs at 16 to 1024 px, then iconutil).
cp assets/AppIcon.icns "$APP/Contents/Resources/AppIcon.icns"
cat > "$APP/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>$NAME</string>
    <key>CFBundleDisplayName</key><string>$NAME</string>
    <key>CFBundleIdentifier</key><string>$BUNDLE_ID</string>
    <key>CFBundleExecutable</key><string>beamstream</string>
    <key>CFBundleIconFile</key><string>AppIcon</string>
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

# Developer ID signatures get the hardened runtime and a secure timestamp, which notarization requires.
case "$IDENTITY" in
    "Developer ID Application:"*)
        codesign --force --sign "$IDENTITY" --identifier "$BUNDLE_ID" \
            --options runtime --timestamp --entitlements scripts/Beamstream.entitlements "$APP"
        ;;
    *)
        codesign --force --sign "$IDENTITY" --identifier "$BUNDLE_ID" "$APP"
        ;;
esac
codesign --verify --strict "$APP"
echo "Built $APP (signed with: $IDENTITY)"

if [ "$MODE" = "--install" ]; then
    mkdir -p "$HOME/Applications"
    pkill -x beamstream 2>/dev/null || true
    rm -rf "$HOME/Applications/$NAME.app"
    cp -R "$APP" "$HOME/Applications/"
    echo "Installed to ~/Applications/$NAME.app"
fi

if [ "$MODE" = "--release" ]; then
    ZIP="target/release/$NAME-$VERSION.zip"
    rm -f "$ZIP"
    ditto -c -k --keepParent "$APP" "$ZIP"
    echo "Sending to Apple for notarization (usually a few minutes)…"
    xcrun notarytool submit "$ZIP" --keychain-profile "$NOTARY_PROFILE" --wait
    # The ticket is stapled to the app so it opens offline too; the zip is made again to include it.
    xcrun stapler staple "$APP"
    rm -f "$ZIP"
    ditto -c -k --keepParent "$APP" "$ZIP"
    spctl --assess --type execute --verbose "$APP"
    echo "Notarized: $ZIP"
fi
