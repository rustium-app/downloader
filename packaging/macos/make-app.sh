#!/usr/bin/env bash
# Wraps the release build in "Rustium Downloader.app" and puts it in a drag-to-Applications .dmg.
# Run on a Mac after `cargo build -p rustium-downloader --release`. Output goes to dist/.
set -euo pipefail
cd "$(dirname "$0")/../.."

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
ARCH=$(uname -m)
APP="dist/Rustium Downloader.app"
DMG="dist/Rustium-Downloader-${VERSION}-macos-${ARCH}.dmg"

rm -rf dist
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/rustium-downloader "$APP/Contents/MacOS/"
cp crates/app/assets/brand/rustium-downloader.icns "$APP/Contents/Resources/"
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
