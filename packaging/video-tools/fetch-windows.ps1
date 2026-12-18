# Fetches the tools the full (website) edition of Rustium Downloader ships for
# video and social downloads, checks each file's SHA-256 against the value
# pinned below (copied from the publisher's own checksum file), and lays them
# out in one folder, ready to sit next to rustium-downloader.exe.
#
# Store editions (Microsoft Store, Mac App Store, Google Play) are built with
# `--no-default-features` and must NOT carry these files.
#
# Usage:  .\fetch-windows.ps1 -Out D:\builds\video-tools
# Licences and sources of every file: see NOTICES.md in this folder.

param(
    [Parameter(Mandatory = $true)][string]$Out
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$tools = @(
    @{
        # yt-dlp 2026.12.12, Unlicense. Checksum from the release's SHA2-256SUMS.
        Name   = 'yt-dlp.exe'
        Url    = 'https://github.com/yt-dlp/yt-dlp/releases/download/2026.12.12/yt-dlp.exe'
        Sha256 = '4ecf269cf8d492df9a1e5c8b52658a2b531bb18cb7739045229707fa3d8c76b6'
    },
    @{
        # FFmpeg 8.1.4 (n8.1.4-43-gfc652537fd), LGPL-3.0-or-later shared build
        # by FFmpeg-Builds (formerly BtbN), autobuild 2026-12-18-12-47.
        Name    = 'ffmpeg.zip'
        Url     = 'https://github.com/FFmpeg-Builds/FFmpeg-Builds/releases/download/autobuild-2026-12-18-12-47/ffmpeg-n8.1.4-43-gfc652537fd-win64-lgpl-shared-8.1.zip'
        Sha256  = '275ecd881e628915b1f3d523d2bff857139cd63de43ff7c1d97b43ea62732f50'
        Extract = 'ffmpeg'
    },
    @{
        # Deno 2.9.9, MIT. yt-dlp needs a JavaScript runtime for YouTube and
        # finds deno.exe in its own folder.
        Name    = 'deno.zip'
        Url     = 'https://github.com/denoland/deno/releases/download/v2.9.9/deno-x86_64-pc-windows-msvc.zip'
        Sha256  = 'efdeb5d780faba02b4af2dddaaae6b360c188f97f0e43774df56e0240b7aeade'
        Extract = 'deno'
    }
)

$dl = Join-Path $Out 'downloads'
New-Item -ItemType Directory -Force $dl | Out-Null

foreach ($t in $tools) {
    $file = Join-Path $dl $t.Name
    if (-not (Test-Path $file) -or (Get-FileHash $file -Algorithm SHA256).Hash.ToLower() -ne $t.Sha256) {
        Write-Host "Downloading $($t.Url)"
        Invoke-WebRequest -Uri $t.Url -OutFile $file -UseBasicParsing -UserAgent 'rustium-downloader'
    }
    $hash = (Get-FileHash $file -Algorithm SHA256).Hash.ToLower()
    if ($hash -ne $t.Sha256) {
        Remove-Item $file -Force
        throw "Checksum mismatch for $($t.Name): got $hash, expected $($t.Sha256)"
    }
    Write-Host "OK $($t.Name) $hash"
}

# yt-dlp.exe goes in as it is.
Copy-Item (Join-Path $dl 'yt-dlp.exe') (Join-Path $Out 'yt-dlp.exe') -Force

# FFmpeg: ffmpeg.exe, ffprobe.exe and their DLLs from bin\, plus its licence.
$tmp = Join-Path $dl 'ffmpeg-x'
if (Test-Path $tmp) { Remove-Item $tmp -Recurse -Force }
Expand-Archive (Join-Path $dl 'ffmpeg.zip') $tmp
$root = Get-ChildItem $tmp -Directory | Select-Object -First 1
Get-ChildItem (Join-Path $root.FullName 'bin') -File |
    Where-Object { $_.Name -ne 'ffplay.exe' } |
    ForEach-Object { Copy-Item $_.FullName (Join-Path $Out $_.Name) -Force }
New-Item -ItemType Directory -Force (Join-Path $Out 'licences') | Out-Null
Copy-Item (Join-Path $root.FullName 'LICENSE.txt') (Join-Path $Out 'licences\FFmpeg-LICENSE.txt') -Force
Remove-Item $tmp -Recurse -Force

# Deno: the single deno.exe.
$tmp = Join-Path $dl 'deno-x'
if (Test-Path $tmp) { Remove-Item $tmp -Recurse -Force }
Expand-Archive (Join-Path $dl 'deno.zip') $tmp
Copy-Item (Join-Path $tmp 'deno.exe') (Join-Path $Out 'deno.exe') -Force
Remove-Item $tmp -Recurse -Force

Copy-Item (Join-Path $PSScriptRoot 'NOTICES.md') (Join-Path $Out 'licences\VIDEO-TOOLS-NOTICES.md') -Force
Write-Host "Video tools ready in $Out"
