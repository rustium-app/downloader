#!/usr/bin/env bash
# Opens the packaged app a few times on a CI Mac and keeps screenshots, so the Mac app can be
# seen without a Mac: the list in light and in dark, and the dashboard in dark, each as the
# whole screen and as the window alone. The tour is marked as seen, so nothing covers the app.
# The first start is also the crash check: an early exit fails the build.
# Run after make-app.sh. Output: $OUT (default dist/screenshots). GitHub's Macs have a 1024 x 768
# screen at 1x (not Retina), so the pictures are not sharp and a 1080 px window is cut off on
# the full-screen ones; the window shots show all of it.
set -euo pipefail
cd "$(dirname "$0")/../.."

BIN="dist/Rustium Downloader.app/Contents/MacOS/rustium-downloader"
OUT=${OUT:-dist/screenshots}
TMP=${RUNNER_TEMP:-${TMPDIR:-/tmp}}
mkdir -p "$OUT"

# The window's id, for `screencapture -l`: the largest normal window of the app's process.
cat > "$TMP/winid.swift" <<'SWIFT'
import CoreGraphics
let pid = Int32(CommandLine.arguments[1]) ?? 0
let info = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
let mine = info.filter { ($0[kCGWindowOwnerPID as String] as? Int32) == pid && ($0[kCGWindowLayer as String] as? Int) == 0 }
func area(_ w: [String: Any]) -> Double {
    let b = w[kCGWindowBounds as String] as? [String: Double] ?? [:]
    return (b["Width"] ?? 0) * (b["Height"] ?? 0)
}
if let best = mine.max(by: { area($0) < area($1) }), let id = best[kCGWindowNumber as String] as? Int {
    print(id)
}
SWIFT
if ! swiftc -O -o "$TMP/winid" "$TMP/winid.swift" 2>"$TMP/winid.err"; then
  echo "No window ids (swiftc failed): full-screen shots only."
  cat "$TMP/winid.err"
fi

# shot <name> <light|dark> <list|dashboard> <seconds>
shot() {
  local name=$1 theme=$2 view=$3 wait=$4
  local data="$TMP/rustium-data-$name"
  rm -rf "$data" && mkdir -p "$data" && touch "$data/tour-seen"
  RUSTIUM_DATA_DIR="$data" RUSTIUM_THEME="$theme" RUSTIUM_START_VIEW="$view" "$BIN" > "$TMP/$name.log" 2>&1 &
  local pid=$!
  sleep "$wait"
  if ! kill -0 "$pid" 2>/dev/null; then
    echo "The app exited early ($name). Its output:"
    cat "$TMP/$name.log"
    return 1
  fi
  screencapture -x "$OUT/$name-screen.png" || true
  if [ -x "$TMP/winid" ]; then
    local wid
    wid=$("$TMP/winid" "$pid" || true)
    if [ -n "$wid" ]; then
      screencapture -x -o -l "$wid" "$OUT/$name-window.png" || true
    else
      echo "No window found for $name."
    fi
  fi
  echo "$name: still running after $wait seconds."
  kill "$pid"
  wait "$pid" 2>/dev/null || true
}

shot list-light light list 15
shot list-dark dark list 8
shot dashboard-dark dark dashboard 8
ls -la "$OUT"
