#!/usr/bin/env bash
# Collects the source of everything the full Android edition's video library puts in the app,
# as GPL-3.0 asks: youtubedl-android 0.18.1, the FFmpeg 7.1.1 and Python 3.12.11 it carries, the
# Termux recipes and patches those are built from (termux-packages 3f525a6), and the source of
# every library in termux-packages.txt, each checked against the SHA-256 its recipe names.
# Writes them and SOURCES.txt (file, where it came from, SHA-256) into the folder given.
#
# Run by .github/workflows/android-sources.yml, not on a desktop: it fetches several hundred MB.
set -euo pipefail

OUT=${1:?usage: fetch.sh OUTPUT_FOLDER}
HERE=$(cd "$(dirname "$0")" && pwd)
TERMUX_COMMIT=3f525a6a33d63029ef954cd3eb469a35062994f2
TP=termux-packages-$TERMUX_COMMIT

mkdir -p "$OUT"
cd "$OUT"
MANIFEST=SOURCES.txt
printf 'File\tFrom\tSHA-256\n' > "$MANIFEST"
FAILED=()
declare -A DONE_URL=()

# fetch NAME URL [SHA256]: downloads URL as NAME and checks it when a SHA-256 is given.
fetch() {
  local name=$1 url=$2 want=${3:-}
  if [ -n "${DONE_URL[$url]:-}" ]; then return 0; fi
  # Explicit returns: a caller's "|| FAILED+=" switches off set -e inside this function.
  curl -fsSL --retry 3 --retry-delay 5 -o "$name" "$url" || return 1
  local got
  got=$(sha256sum "$name" | cut -d' ' -f1) || return 1
  if [ -n "$want" ] && [ "$want" != "SKIP_CHECKSUM" ] && [ "$got" != "$want" ]; then
    rm -f "$name"
    echo "Checksum does not match for $url" >&2
    return 1
  fi
  DONE_URL[$url]=1
  printf '%s\t%s\t%s\n' "$name" "$url" "$got" >> "$MANIFEST"
}

# fetch_git NAME URL BRANCH: a recipe that builds from a git tag or branch, kept as a tarball.
fetch_git() {
  local name=$1 url=$2 branch=$3 work
  work=$(mktemp -d)
  git clone --quiet --depth 1 ${branch:+--branch "$branch"} "$url" "$work/src" || return 1
  tar -czf "$name" -C "$work" src || return 1
  rm -rf "$work"
  printf '%s\t%s\t%s\n' "$name" "git: $url ${branch:-default branch}" "$(sha256sum "$name" | cut -d' ' -f1)" >> "$MANIFEST"
}

fetch youtubedl-android-0.18.1.tar.gz https://github.com/yausername/youtubedl-android/archive/refs/tags/0.18.1.tar.gz
fetch ffmpeg-7.1.1.tar.xz https://ffmpeg.org/releases/ffmpeg-7.1.1.tar.xz
fetch Python-3.12.11.tar.xz https://www.python.org/ftp/python/3.12.11/Python-3.12.11.tar.xz
fetch "$TP.tar.gz" "https://github.com/termux/termux-packages/archive/$TERMUX_COMMIT.tar.gz"

work=$(mktemp -d)
tar -xzf "$TP.tar.gz" -C "$work"
RECIPES=$work/$TP

while read -r pkg; do
  case "$pkg" in ""|"#"*) continue ;; esac
  dir=""
  for repo in packages root-packages x11-packages; do
    if [ -f "$RECIPES/$repo/$pkg/build.sh" ]; then dir="$RECIPES/$repo/$pkg"; break; fi
  done
  if [ -z "$dir" ]; then FAILED+=("$pkg: no recipe at $TERMUX_COMMIT"); continue; fi

  # Read the recipe's source addresses, checksums and git branch in a throwaway shell.
  mapfile -t entries < <(
    set +eu
    TERMUX_PREFIX=/data/data/com.termux/files/usr TERMUX_ARCH=aarch64 TERMUX_PKG_BUILDER_DIR=$dir
    # shellcheck disable=SC1091
    source "$dir/build.sh" > /dev/null 2>&1
    for i in "${!TERMUX_PKG_SRCURL[@]}"; do
      printf '%s\x1f%s\x1f%s\n' "${TERMUX_PKG_SRCURL[$i]}" "${TERMUX_PKG_SHA256[$i]:-}" "${TERMUX_PKG_GIT_BRANCH:-}"
    done
  )

  if [ ${#entries[@]} -eq 0 ] || [ -z "${entries[0]%%$'\x1f'*}" ]; then
    # The code lives in termux-packages itself (in the tarball above).
    printf '%s\t%s\t%s\n' "$pkg" "in $TP.tar.gz, ${dir#"$RECIPES"/}" "-" >> "$MANIFEST"
    continue
  fi

  for entry in "${entries[@]}"; do
    # A unit separator, not a tab: a tab would let an empty checksum vanish.
    IFS=$'\x1f' read -r url sum branch <<< "$entry"
    case "$url" in
      git+*)
        fetch_git "$pkg--git.tar.gz" "${url#git+}" "$branch" || FAILED+=("$pkg: $url") ;;
      *)
        file=${url%%\?*}
        fetch "$pkg--${file##*/}" "$url" "$sum" || FAILED+=("$pkg: $url") ;;
    esac
  done
done < "$HERE/termux-packages.txt"

rm -rf "$work"
ls -la
if [ ${#FAILED[@]} -gt 0 ]; then
  printf 'Could not collect:\n' >&2
  printf '  %s\n' "${FAILED[@]}" >&2
  exit 1
fi
echo "All sources collected and checked: $(($(wc -l < "$MANIFEST") - 1)) entries in $MANIFEST"
