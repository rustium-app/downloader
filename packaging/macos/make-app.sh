#!/usr/bin/env bash
# Wraps the release build in "Rustium Downloader.app" and puts it in a drag-to-Applications .dmg.
# Run on a Mac after `cargo build -p rustium-downloader --release`. Output goes to dist/.
# Optional: BIN=<path to the binary> (for example a universal one made with lipo) and
# ARCH=<name in the .dmg file name> (default: this Mac's, arm64 or x86_64); NOTICES=<path to
# THIRD-PARTY-NOTICES.txt> (default: next to the binary).
set -euo pipefail
cd "$(dirname "$0")/../.."

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
ARCH=${ARCH:-$(uname -m)}
BIN=${BIN:-target/release/rustium-downloader}
NOTICES=${NOTICES:-$(dirname "$BIN")/THIRD-PARTY-NOTICES.txt}
APP="dist/Rustium Downloader.app"
DMG="dist/Rustium-Downloader-${VERSION}-macos-${ARCH}.dmg"

rm -rf dist
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/rustium-downloader"
cp crates/app/assets/brand/rustium-downloader.icns "$APP/Contents/Resources/"
cp LICENSE NOTICE "$APP/Contents/Resources/"
if [ -f "$NOTICES" ]; then
  cp "$NOTICES" "$APP/Contents/Resources/THIRD-PARTY-NOTICES.txt"
else
  echo "warning: no THIRD-PARTY-NOTICES.txt at $NOTICES (make it with scripts/third_party_notices.py)"
fi
sed "s/@VERSION@/${VERSION}/g" packaging/macos/Info.plist > "$APP/Contents/Info.plist"
printf 'APPL????' > "$APP/Contents/PkgInfo"
plutil -lint "$APP/Contents/Info.plist"

# Ad-hoc signature: Apple silicon only runs signed code, and this keeps the bundle consistent.
# It is not a Developer ID signature, so macOS still asks the user to allow the app once.
codesign --force --deep --sign - "$APP"
codesign --verify --deep --strict "$APP"

STAGE=dist/dmg
mkdir -p "$STAGE"
cp -R "$APP" "$STAGE/"
ln -s /Applications "$STAGE/Applications"
hdiutil create -volname "Rustium Downloader" -srcfolder "$STAGE" -ov -format UDZO "$DMG"
rm -rf "$STAGE"

echo "Made $DMG"
