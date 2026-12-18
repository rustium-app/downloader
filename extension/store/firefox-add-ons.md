# Firefox Add-ons (AMO) listing (draft, not submitted)

Upload: `rustium-downloader-<version>-firefox.zip`. Add-on id: `downloader@rustium.app`
(fixed in the manifest, already allowed by the app, so no id step is needed).

**Name:** Rustium Downloader

**Summary** (250 characters at most):
Send links, pages of links and videos to Rustium Downloader, the free and open source download manager for Windows and Mac. Downloads you start in Firefox can go to the app on their own.

**Description:** as in chrome-web-store.md.

**Categories:** Download Management; Photos, Music & Videos

**Tags:** download manager, downloads, video, torrent, links

**Homepage:** https://rustium.app/downloader
**Support site:** https://github.com/rustium-app/downloader/issues
**Licence:** Apache License 2.0 (match the repository's licence at upload time)
**Privacy policy:** the text of privacy.md

**Data collection (manifest data_collection_permissions):** none.

**Notes to reviewer:**
The code is plain JavaScript, not built or minified; the uploaded files are the source.
The add-on talks only to the Rustium Downloader desktop app through native messaging. To test, install the app from https://rustium.app/downloader and open it once: it writes HKCU\Software\Mozilla\NativeMessagingHosts\app.rustium.downloader on Windows, or ~/Library/Application Support/Mozilla/NativeMessagingHosts/app.rustium.downloader.json on a Mac. Then right-click a link and choose "Download with Rustium Downloader". Without the app, the toolbar panel shows "Not connected" and Firefox keeps every download.
