#!/usr/bin/env bash
# Builds the LGPL ffmpeg and ffprobe the Mac edition fetches on first video use, for the Mac
# CI job (macos-latest, Apple silicon). UNTESTED: written on Windows on 22 Dec 2026.
#
# No trustworthy ready-made LGPL ffmpeg exists for macOS (the usual Mac builds include GPL
# parts), so we build one: FFmpeg 8.1.4 with its own encoders plus LAME for mp3 (LGPL), no GPL
# or non-free parts, static, nothing taken from the build machine (--disable-autodetect)
# except Apple's own frameworks.
#
# Usage: packaging/video-tools/build-ffmpeg-mac.sh arm64|x86_64 <out-dir>
# Output: <out-dir>/ffmpeg-8.1.4-lgpl-macos-<arch>.zip holding a top folder with bin/ffmpeg,
#         bin/ffprobe and LICENSE.txt (the layout the app unpacks), and the zip's SHA-256.
# Then: sign both programs with the Developer ID (codesign --options runtime --timestamp),
# zip again, upload the zip, the FFmpeg and LAME source tarballs and this script to the
# release page (video-kit-1), and pin the zip in crates/engine/src/video/kit.rs.
set -euo pipefail
ARCH="${1:?arm64 or x86_64}"
OUT="$(mkdir -p "${2:?out dir}" && cd "$2" && pwd)"
FFMPEG=8.1.4
LAME=3.100
WORK="$(mktemp -d)"
PREFIX="$WORK/prefix"
NAME="ffmpeg-$FFMPEG-lgpl-macos-$ARCH"
export MACOSX_DEPLOYMENT_TARGET=11.0
CFLAGS="-arch $ARCH -mmacosx-version-min=$MACOSX_DEPLOYMENT_TARGET"

cd "$WORK"
curl -fsSLO "https://ffmpeg.org/releases/ffmpeg-$FFMPEG.tar.xz"
curl -fsSLO "https://ffmpeg.org/releases/ffmpeg-$FFMPEG.tar.xz.asc"
curl -fsSL -o "lame-$LAME.tar.gz" "https://downloads.sourceforge.net/project/lame/lame/$LAME/lame-$LAME.tar.gz"
# Check FFmpeg's release signature (FFmpeg release signing key, fetched from ffmpeg.org).
curl -fsSL https://ffmpeg.org/ffmpeg-devel.asc | gpg --import
gpg --verify "ffmpeg-$FFMPEG.tar.xz.asc" "ffmpeg-$FFMPEG.tar.xz"
# LAME 3.100: pin the tarball's SHA-256 (from lame.sourceforge.io).
echo "ddfe36cab873794038ae2c1210557ad34857a4b6bdc515785d1da9e175b1da1e  lame-$LAME.tar.gz" | shasum -a 256 -c -

tar xf "lame-$LAME.tar.gz"
(cd "lame-$LAME" && ./configure --prefix="$PREFIX" --host="$ARCH-apple-darwin" --disable-shared --enable-static \
    --disable-frontend --disable-decoder CFLAGS="$CFLAGS" LDFLAGS="$CFLAGS" && make -j"$(sysctl -n hw.ncpu)" && make install)

tar xf "ffmpeg-$FFMPEG.tar.xz"
cd "ffmpeg-$FFMPEG"
./configure \
    --prefix="$PREFIX" --arch="$ARCH" --target-os=darwin --enable-cross-compile \
    --cc=clang --extra-cflags="$CFLAGS -I$PREFIX/include" --extra-ldflags="$CFLAGS -L$PREFIX/lib" \
    --enable-version3 --disable-gpl --disable-nonfree \
    --disable-autodetect --enable-videotoolbox --enable-audiotoolbox \
    --enable-libmp3lame \
    --enable-static --disable-shared --disable-ffplay --disable-doc --disable-debug
make -j"$(sysctl -n hw.ncpu)"
# The configure line must not have switched GPL or non-free parts on.
./ffmpeg -hide_banner -buildconf | grep -q -- "--disable-gpl"
./ffmpeg -hide_banner -L | head -n 3 | grep -qi "LGPL"
./ffmpeg -hide_banner -encoders | grep -q libmp3lame

mkdir -p "$WORK/$NAME/bin"
cp ffmpeg ffprobe "$WORK/$NAME/bin/"
cp COPYING.LGPLv3 "$WORK/$NAME/LICENSE.txt"
cd "$WORK"
ditto -c -k --keepParent "$NAME" "$OUT/$NAME.zip"
shasum -a 256 "$OUT/$NAME.zip" | tee "$OUT/$NAME.zip.sha256"
cp "ffmpeg-$FFMPEG.tar.xz" "lame-$LAME.tar.gz" "$OUT/"
