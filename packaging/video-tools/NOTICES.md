# Third-party tools in the full edition (video and social downloads)

These programs ship next to Rustium Downloader in the website and GitHub
editions only. Store editions are built without the `video-sites` feature and
carry none of them. Rustium runs each one as a separate program; none is
linked into Rustium itself.

| File | Version | Licence | Source |
|---|---|---|---|
| `yt-dlp.exe` / `yt-dlp_macos` | 2026.12.12 (kept current by the app, see below) | The Unlicense (public domain) | https://github.com/yt-dlp/yt-dlp |
| `ffmpeg.exe`, `ffprobe.exe` and the `av*.dll`, `sw*.dll` libraries (Windows) | FFmpeg 8.1.4 (n8.1.4-43-gfc652537fd), LGPL "shared" build, autobuild 2026-12-18-12-47 | GNU LGPL 3 or later (configured with `--enable-version3`, without GPL or non-free parts) | Build: https://github.com/FFmpeg-Builds/FFmpeg-Builds (formerly BtbN/FFmpeg-Builds). Source: https://ffmpeg.org/releases/ and https://git.ffmpeg.org/ffmpeg.git, tag n8.1.4 |
| `deno.exe` / `deno` | 2.9.9 | MIT | https://github.com/denoland/deno |

## Checksums (SHA-256, from each publisher's own checksum file)

- `yt-dlp.exe` 2026.12.12: `4ecf269cf8d492df9a1e5c8b52658a2b531bb18cb7739045229707fa3d8c76b6`
- `yt-dlp_macos` 2026.12.12: `1f5896e8d8f6a29c97ce1b9831923284cbe852d086a52b9d7286065e5bbed619`
- `ffmpeg-n8.1.4-43-gfc652537fd-win64-lgpl-shared-8.1.zip`: `275ecd881e628915b1f3d523d2bff857139cd63de43ff7c1d97b43ea62732f50`
- `deno-x86_64-pc-windows-msvc.zip` 2.9.9: `efdeb5d780faba02b4af2dddaaae6b360c188f97f0e43774df56e0240b7aeade`
- `deno-aarch64-apple-darwin.zip` 2.9.9: `09a92f9c78ae8f6215631156dd5585f038aa81f9e20d185d6f8a7dcfe925e17f`

## LGPL notes for FFmpeg

- The build is the LGPL variant: no `--enable-gpl`, no `--enable-nonfree`; it is configured with `--enable-version3`, so the licence is LGPL version 3 or later.
- It is the "shared" variant, so the FFmpeg libraries are separate DLLs that
  anyone can replace with their own build.
- FFmpeg's licence text ships as `licences/FFmpeg-LICENSE.txt`.
- The exact source is the FFmpeg tag above; the build scripts are in the
  FFmpeg-Builds repository. Keep a copy of both with each release, so the
  source can be supplied on request for as long as that release is offered.
- macOS: no LGPL build is published for Mac. The Mac edition needs its own
  LGPL build (FFmpeg configured without `--enable-gpl`), made in the Mac CI
  job. Until then the Mac app finds an ffmpeg on the system, or downloads
  single-file formats only.

## Keeping yt-dlp current

Sites change often, so the app checks yt-dlp's latest GitHub release when it
starts (at most once a day) and when asked (the Video menu). A newer
`yt-dlp` is saved in the app's data folder only after its SHA-256 matches the
release's `SHA2-256SUMS` file, and is used from then on. The bundled copy is
never changed.
