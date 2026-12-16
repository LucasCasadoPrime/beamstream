#!/bin/sh
# Publishes the version in Cargo.toml: tags it, has the "Publish release" workflow release the notarized
# zip that `scripts/bundle.sh --release` made, then points the Homebrew cask at it.
#
#   scripts/bundle.sh --release && scripts/publish-release.sh
#
# The zip goes up as a draft first and the workflow publishes it, so the release is shown as made by
# github-actions rather than by whoever ran this. Needs gh, logged in with push access to both repos.
set -eu

cd "$(dirname "$0")/.."
REPO=getbeamstream/beamstream
TAP=getbeamstream/homebrew-tap
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
ZIP="target/release/Beamstream-$VERSION.zip"
[ -f "$ZIP" ] || { echo "No $ZIP: run scripts/bundle.sh --release first."; exit 1; }

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
cp "$ZIP" "$WORK/Beamstream.zip"
SHA=$(shasum -a 256 "$WORK/Beamstream.zip" | cut -d' ' -f1)

git rev-parse -q --verify "refs/tags/v$VERSION" >/dev/null || git tag "v$VERSION"
git push -q origin "v$VERSION"

gh release create "upload-v$VERSION" "$WORK/Beamstream.zip" --repo "$REPO" --draft \
    --title "Upload for $VERSION" --notes "Temporary: the Publish release workflow replaces it."
gh workflow run publish-release.yml --repo "$REPO" -f version="$VERSION"
sleep 5
RUN=$(gh run list --repo "$REPO" --workflow publish-release.yml --limit 1 --json databaseId -q '.[0].databaseId')
gh run watch "$RUN" --repo "$REPO" --exit-status

# The cask names the version and the zip's checksum; commits use the project's author, not the local one.
gh repo clone "$TAP" "$WORK/tap" -- -q
sed -i '' "s/^  version \".*\"/  version \"$VERSION\"/; s/^  sha256 \".*\"/  sha256 \"$SHA\"/" "$WORK/tap/Casks/beamstream.rb"
git -C "$WORK/tap" -c user.name=CSD -c user.email=noreply@getbeamstream.github.io \
    commit -qam "Update Beamstream to $VERSION"
git -C "$WORK/tap" push -q
echo "Published https://github.com/$REPO/releases/tag/v$VERSION and updated the cask."
