; Rustium Downloader for Windows: a per-user installer (no admin rights needed).
; Built by make-windows.ps1 with Inno Setup 6:
;   ISCC.exe /DAppVersion=0.1.0 /DStageDir=<folder with the exe> /DOutputDir=<out> rustium-downloader.iss
;
; Installs to %LOCALAPPDATA%\Programs\Rustium Downloader, adds a Start menu entry and an
; uninstaller (Settings > Apps). The download list in %APPDATA%\Rustium\Downloader stays when
; the app is removed. integrations.iss, included before [Code], holds the hooks for file
; associations, browser native messaging and Explorer verbs.
;
; Silent update (what the app's updater runs):
;   Rustium-Downloader-<v>-windows-x64-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /RELAUNCH=1

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef StageDir
  #define StageDir "..\..\target\release"
#endif
#ifndef OutputDir
  #define OutputDir "..\..\dist"
#endif

#define AppName "Rustium Downloader"
#define AppExe "rustium-downloader.exe"

[Setup]
; Never change AppId: it is how Windows knows a new version replaces the old one.
AppId={{5418381F-9BEC-46CB-AEE9-BBB95A716EF4}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=The Rustium Downloader authors
AppPublisherURL=https://rustium.app/downloader
AppSupportURL=https://github.com/rustium-app/downloader/issues
AppUpdatesURL=https://github.com/rustium-app/downloader/releases
AppCopyright=Copyright 2026 The Rustium Downloader authors. Apache License 2.0.
VersionInfoVersion={#AppVersion}
VersionInfoProductName={#AppName}
VersionInfoDescription={#AppName} installer
; Per user: {autopf} is %LOCALAPPDATA%\Programs when no admin rights are asked for.
PrivilegesRequired=lowest
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
DisableDirPage=auto
DisableReadyPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
; Windows 10 version 1809 or later (GPUI needs DXGI 1.6), and Windows 11. x64 only.
MinVersion=10.0.17763
OutputDir={#OutputDir}
OutputBaseFilename=Rustium-Downloader-{#AppVersion}-windows-x64-setup
SetupIconFile=..\..\crates\app\assets\brand\rustium-downloader.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes
; Closes a running copy (Restart Manager) before files are replaced.
CloseApplications=yes
RestartApplications=no
SetupMutex=RustiumDownloaderSetup
; integrations.iss may register file types; this tells Explorer to refresh them.
ChangesAssociations=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#StageDir}\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\..\NOTICE"; DestDir: "{app}"; DestName: "NOTICE.txt"; Flags: ignoreversion
Source: "{#StageDir}\THIRD-PARTY-NOTICES.txt"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist

[InstallDelete]
; A portable copy's marker must never end up in the installed folder.
Type: files; Name: "{app}\portable.txt"

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"; Comment: "Downloads, torrents and your TV"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent
; After a silent update the updater asks for the app to be opened again.
Filename: "{app}\{#AppExe}"; Flags: nowait; Check: RelaunchAfterUpdate

[UninstallDelete]
; Files the updater leaves next to the app.
Type: filesandordirs; Name: "{app}\update"

; File associations, native messaging and Explorer verbs.
#include "integrations.iss"

[Code]
function RelaunchAfterUpdate: Boolean;
begin
  Result := WizardSilent and (ExpandConstant('{param:RELAUNCH|0}') = '1');
end;
