# Microsoft Edge Add-ons listing (draft, not submitted)

Upload the same `rustium-downloader-<version>-chromium.zip` as the Chrome Web Store.
Edge gives the listing its own id: add it to `CHROMIUM_IDS` in `crates/handoff/src/lib.rs`
before the listing goes public (as in chrome-web-store.md).

**Name:** Rustium Downloader

**Short description:**
Send links, pages of links and videos to Rustium Downloader, the free download manager for Windows and Mac.

**Description:** as in chrome-web-store.md, with "Hold Alt" kept (Edge on Mac uses Option).

**Category:** Productivity

**Search terms** (7 at most): download manager, downloader, download links, link grabber, torrent, batch download, resume downloads

**Privacy policy URL:** https://rustium.app/privacy (page still to be written; see privacy.md)
**Website:** https://rustium.app/downloader
**Support:** https://github.com/rustium-app/downloader/issues

**Notes for certification:**
The extension needs the free Rustium Downloader desktop app, which registers itself with Edge on first start (HKCU\Software\Microsoft\Edge\NativeMessagingHosts\app.rustium.downloader). To test: install the app from https://rustium.app/downloader, open it once, then right-click any link and choose "Download with Rustium Downloader". Without the app the toolbar panel says "Not connected" and downloads stay with Edge.
