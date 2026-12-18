; Hooks for the integrations work: file associations, browser native messaging and Explorer
; verbs. Included by rustium-downloader.iss just before its [Code] section. Everything is per
; user (HKCU), so no admin rights are needed. While this file holds only comments, the
; installer works as it is.
;
; Constants that are ready to use: {app} (install folder), {#AppExe} (rustium-downloader.exe),
; {#StageDir} (the folder make-windows.ps1 fills; put extra files there, for example the
; native messaging manifests).
;
; A [Code] section may be added here too. For an event function, put an attribute above it
; so it runs alongside the main script's own handlers, for example:
;   <event('CurStepChanged')>
;   procedure IntegrationsStepChanged(CurStep: TSetupStep);
;
; The portable zip runs no installer: whatever is registered here, the app should also be able
; to register itself (for example from a setting), and undo it.

[Files]
; Native messaging host manifests:
; Source: "{#StageDir}\native-messaging\*"; DestDir: "{app}\native-messaging"; Flags: ignoreversion recursesubdirs

[Registry]
; .torrent files ("Open with" list, without taking over the default):
; Root: HKCU; Subkey: "Software\Classes\RustiumDownloader.torrent"; ValueType: string; ValueName: ""; ValueData: "Torrent file"; Flags: uninsdeletekey
; Root: HKCU; Subkey: "Software\Classes\RustiumDownloader.torrent\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\{#AppExe},0"
; Root: HKCU; Subkey: "Software\Classes\RustiumDownloader.torrent\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
; Root: HKCU; Subkey: "Software\Classes\.torrent\OpenWithProgids"; ValueType: string; ValueName: "RustiumDownloader.torrent"; ValueData: ""; Flags: uninsdeletevalue
;
; magnet: links:
; Root: HKCU; Subkey: "Software\Classes\magnet"; ValueType: string; ValueName: ""; ValueData: "URL:Magnet link"; Flags: uninsdeletekey
; Root: HKCU; Subkey: "Software\Classes\magnet"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
; Root: HKCU; Subkey: "Software\Classes\magnet\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
;
; Browser native messaging (Chrome, Brave, Vivaldi and Opera read Chrome's key; Edge and
; Firefox have their own):
; Root: HKCU; Subkey: "Software\Google\Chrome\NativeMessagingHosts\app.rustium.downloader"; ValueType: string; ValueName: ""; ValueData: "{app}\native-messaging\chromium.json"; Flags: uninsdeletekey
; Root: HKCU; Subkey: "Software\Microsoft\Edge\NativeMessagingHosts\app.rustium.downloader"; ValueType: string; ValueName: ""; ValueData: "{app}\native-messaging\chromium.json"; Flags: uninsdeletekey
; Root: HKCU; Subkey: "Software\Mozilla\NativeMessagingHosts\app.rustium.downloader"; ValueType: string; ValueName: ""; ValueData: "{app}\native-messaging\firefox.json"; Flags: uninsdeletekey
;
; Explorer verbs (right-click a .torrent file):
; Root: HKCU; Subkey: "Software\Classes\RustiumDownloader.torrent\shell\rustium"; ValueType: string; ValueName: ""; ValueData: "Download with Rustium Downloader"
; Root: HKCU; Subkey: "Software\Classes\RustiumDownloader.torrent\shell\rustium\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
