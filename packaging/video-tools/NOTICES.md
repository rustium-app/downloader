# Third-party tools for video and social downloads

The full (website and GitHub) edition does not bundle these programs, so the installer stays
about 17 MB. The first time someone adds a video, the Add dialog shows the one-time download
size and fetches them into `<data folder>/video/bin`, with real progress. Each file is used
only after its SHA-256 matches: yt-dlp against its release's `SHA2-256SUMS` and GitHub's own
record, ffmpeg and Deno against the values pinned in `crates/engine/src/video/kit.rs` (the only
place the addresses live). Store editions are built without the `video-sites` feature and
fetch nothing. Rustium runs each program separately; none is linked into Rustium itself, so
the app stays Apache-2.0.

| Program | Version | Licence | Windows download | Mac download |
|---|---|---|---|---|
| yt-dlp | latest release, kept current | The Unlicense (public domain) | `yt-dlp.exe` (about 24 MB) | `yt-dlp_macos` (about 38 MB) |
| FFmpeg (`ffmpeg`, `ffprobe` and, on Windows, its `av*`/`sw*` DLLs) | 8.1.4 (n8.1.4-43-gfc652537fd), LGPL shared build, FFmpeg-Builds autobuild 2026-12-18-12-47 | GNU LGPL 3 or later (`--enable-version3`, no GPL or non-free parts) | 81.4 MB zip | none yet (see below) |
| Deno | 2.9.9 | MIT | 44.4 MB zip | 39.7 MB (Apple silicon), 44.3 MB (Intel) |

A first video on Windows therefore downloads about 150 MB once (about 290 MB on disk).

Beside the tools the app writes `licences/FFmpeg-LICENSE.txt` (from the FFmpeg zip) and
`licences/VIDEO-TOOLS-NOTICES.txt` (what each program is, its licence, the Deno and yt-dlp
licence texts, and where FFmpeg's source is).

## Checksums (SHA-256)

- `ffmpeg-n8.1.4-43-gfc652537fd-win64-lgpl-shared-8.1.zip`: `275ecd881e628915b1f3d523d2bff857139cd63de43ff7c1d97b43ea62732f50`
- `deno-x86_64-pc-windows-msvc.zip` 2.9.9: `efdeb5d780faba02b4af2dddaaae6b360c188f97f0e43774df56e0240b7aeade`
- `deno-aarch64-apple-darwin.zip` 2.9.9: `09a92f9c78ae8f6215631156dd5585f038aa81f9e20d185d6f8a7dcfe925e17f`
- `deno-x86_64-apple-darwin.zip` 2.9.9: `a9b39ef1fb1839eb3a5c37573f3967ce43be4ea0cc0592cacec7a924b2f9e6cb`

## Our own copies (to host on the release page)

The app tries `https://github.com/rustium-app/downloader/releases/download/video-kit-1/<file>`
first and the publisher's address second. FFmpeg-Builds deletes old autobuilds, so the pinned
ffmpeg will disappear upstream; the copy on our release page keeps it reachable. Upload to a
release tagged `video-kit-1` (the files unchanged, so the checksums above stay valid):

- `ffmpeg-n8.1.4-43-gfc652537fd-win64-lgpl-shared-8.1.zip`
- `deno-2.9.9-x86_64-pc-windows-msvc.zip` (the file `deno-x86_64-pc-windows-msvc.zip`, renamed)
- `deno-2.9.9-aarch64-apple-darwin.zip` and `deno-2.9.9-x86_64-apple-darwin.zip` (renamed likewise)
- for the LGPL source offer: `ffmpeg-8.1.4.tar.xz` (https://ffmpeg.org/releases/), the
  FFmpeg-Builds scripts at the autobuild's commit, and later the Mac build's sources and
  `build-ffmpeg-mac.sh`.

To move to another build: change the piece in `kit.rs` (file name, address, SHA-256, size),
upload the new file to the release page, and update this list.

## macOS

No trustworthy ready-made LGPL ffmpeg exists for macOS: the common Mac builds include GPL
parts, and conda-forge's LGPL packages are not standalone programs. The Mac CI must build one:
`packaging/video-tools/build-ffmpeg-mac.sh arm64|x86_64` (FFmpeg 8.1.4 with LAME for mp3, no
GPL or non-free parts, static, signature and checksum of the sources checked; untested so
far). Sign the two programs, upload the zips with their sources, and pin them in `kit.rs` as
`FFMPEG_MAC_ARM` / `FFMPEG_MAC_X64` next to Deno.

Until then a Mac fetches yt-dlp and Deno, and uses an ffmpeg it already has (Homebrew's
`/opt/homebrew/bin` and `/usr/local/bin` are searched). Without any ffmpeg: only formats that
already hold picture and sound together (on YouTube usually 360p), sound only as m4a (no mp3),
and subtitles saved beside the video instead of inside it.

## Keeping yt-dlp current

Sites change often, so the app checks yt-dlp's latest GitHub release when it starts (at most
once a day) and when asked ("Check for update" in the Add dialog). A newer `yt-dlp` is saved
in the data folder only after its SHA-256 matches the release's `SHA2-256SUMS` file.

## fetch-windows.ps1

Kept for development and tests (`RUSTIUM_VIDEO_TOOLS`); no packaging step uses it.
