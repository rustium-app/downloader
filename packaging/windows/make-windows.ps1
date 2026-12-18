# Makes the Windows installer and the portable zip from a release build.
# Run from anywhere after `cargo build -p rustium-downloader --release`:
#   pwsh packaging/windows/make-windows.ps1 [-Exe <path>] [-OutDir <folder>] [-Notices <file>]
# Needs Inno Setup 6 (ISCC.exe): set $env:ISCC, or install it (winget install JRSoftware.InnoSetup).
# Output: Rustium-Downloader-<version>-windows-x64-setup.exe and -portable.zip in OutDir.
param(
    [string]$Exe = "",
    [string]$OutDir = "dist",
    [string]$Notices = ""
)
$ErrorActionPreference = "Stop"
$root = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
Set-Location $root

$version = (Select-String -Path "Cargo.toml" -Pattern '^version = "(.+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
if (-not $Exe) {
    $targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root "target" }
    $Exe = Join-Path $targetDir "release\rustium-downloader.exe"
}
if (-not (Test-Path $Exe)) { throw "No release build at $Exe. Run: cargo build -p rustium-downloader --release" }
if (-not $Notices) { $Notices = Join-Path (Split-Path $Exe) "THIRD-PARTY-NOTICES.txt" }

New-Item -ItemType Directory -Force $OutDir | Out-Null
$out = (Resolve-Path $OutDir).Path
$stage = Join-Path $out "stage"
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item $Exe (Join-Path $stage "rustium-downloader.exe")
if (Test-Path $Notices) {
    Copy-Item $Notices (Join-Path $stage "THIRD-PARTY-NOTICES.txt")
} else {
    Write-Warning "No THIRD-PARTY-NOTICES.txt at $Notices (make it with scripts/third_party_notices.py)"
}

# The installer.
$iscc = @(
    $env:ISCC,
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
    "$env:ProgramFiles\Inno Setup 6\ISCC.exe",
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
if (-not $iscc) { throw "Inno Setup 6 not found. Install it (winget install JRSoftware.InnoSetup) or set `$env:ISCC." }
& $iscc /Qp "/DAppVersion=$version" "/DStageDir=$stage" "/DOutputDir=$out" (Join-Path $PSScriptRoot "rustium-downloader.iss")
if ($LASTEXITCODE -ne 0) { throw "ISCC failed ($LASTEXITCODE)" }

# The portable zip: one folder with the app, its notices and portable.txt, which makes the app
# keep its download list in a "data" folder beside it instead of in %APPDATA%.
$portable = Join-Path $out "portable"
$folder = Join-Path $portable "Rustium Downloader"
if (Test-Path $portable) { Remove-Item -Recurse -Force $portable }
New-Item -ItemType Directory -Force $folder | Out-Null
Copy-Item (Join-Path $stage "*") $folder
Copy-Item "LICENSE" (Join-Path $folder "LICENSE.txt")
Copy-Item "NOTICE" (Join-Path $folder "NOTICE.txt")
Copy-Item (Join-Path $PSScriptRoot "portable.txt") (Join-Path $folder "portable.txt")
$zip = Join-Path $out "Rustium-Downloader-$version-windows-x64-portable.zip"
if (Test-Path $zip) { Remove-Item -Force $zip }
# Windows' own tar.exe (bsdtar, part of Windows 10 and later) writes standard zip entries;
# Windows PowerShell's Compress-Archive writes backslashes that other unzip tools mishandle.
# Called by full path: Git's GNU tar, often first on PATH, cannot write zip files.
& "$env:SystemRoot\System32\tar.exe" -a -c -f $zip -C $portable "Rustium Downloader"
if ($LASTEXITCODE -ne 0) { throw "tar failed ($LASTEXITCODE)" }

Remove-Item -Recurse -Force $stage, $portable
Get-ChildItem $out -Filter "Rustium-Downloader-$version-windows-*" | ForEach-Object {
    "{0}  {1:N1} MB" -f $_.Name, ($_.Length / 1MB)
}
