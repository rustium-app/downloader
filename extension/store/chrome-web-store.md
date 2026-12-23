# Chrome Web Store listing (draft, not submitted)

Upload: `rustium-downloader-<version>-chromium.zip` from `python extension/build.py`.
The same zip goes to Edge Add-ons and Opera add-ons (see their files).

## Before the first upload
1. Upload the zip as a draft (do not publish yet). The dashboard then shows the item id.
2. Add that id to `CHROMIUM_IDS` in `crates/handoff/src/lib.rs` and ship an app release with it.
   Without it, the store copy of the extension can't reach the app (the browser only lets
   listed ids talk to the app's helper).
3. Then submit for review.

## Store listing

**Name:** Rustium Downloader

**Summary** (132 characters at most):
Send links, pages of links and videos to Rustium Downloader, the free download manager for Windows and Mac.

**Category:** Tools

**Language:** English

**Description:**
Rustium Downloader is a free, open source download manager for Windows and Mac. This extension connects your browser to it.

What it adds:
- Right-click any link, picture, video or song and choose "Download with Rustium Downloader".
- Right-click a page or selected text and choose "Download all links with Rustium Downloader" to pick links by type: videos, music, pictures, documents, programs, archives and torrents.
- Downloads you start in the browser go to Rustium Downloader on their own. Hold Alt (Option on a Mac) while you click to keep one in the browser, or switch catching off for a site.
- A small "Download video" button appears over videos that play.
- The panel shows whether the app is connected. If it isn't, Settings > Browser in the app connects it in one click (Connect, or Reinstall if something broke).

You need the Rustium Downloader app, free from rustium.app/downloader. The extension talks to the app on your computer through the browser's own messaging. Nothing goes over the network, no port is opened, and nothing about you is collected.

Keyboard shortcuts: Alt+Shift+R opens the panel, Alt+Shift+L picks links on the page.

Open source: github.com/rustium-app/downloader

**Official URL / homepage:** https://rustium.app/downloader
**Support URL:** https://github.com/rustium-app/downloader/issues
**Privacy policy URL:** https://rustium.app/privacy/

**Screenshots** (1280x800), in D:\builds\shots\integrations\store\: 1-download-all-links.png (the "Download links" panel), 2-video-button.png (the video button over a video), 3-panel-connected.png (the toolbar panel showing Connected). Taken from a throwaway profile on sample pages only. The same three fit Edge Add-ons and Opera.

**Small promo tile** (440x280): small-tile-440x280.png in the same folder.

## Privacy practices tab

**Single purpose:**
Hand downloads from the browser to the Rustium Downloader app on the same computer: links, pages of links and videos the user chooses, and downloads the browser starts.

**Permission justifications:**
- `contextMenus`: adds "Download with Rustium Downloader" and "Download all links with Rustium Downloader" to the right-click menu.
- `downloads`: notices downloads the browser starts so they can go to the app instead, and removes the browser's copy once the app has it. Off for any site the user chooses, and for private windows.
- `nativeMessaging`: the only way the extension talks to the app, on the same computer. No network.
- `scripting` and `activeTab`: when the user asks for "Download all links", reads the links of that one tab to list them.
- `storage`: keeps the user's switches (catch downloads, sites to leave alone, video button).
- Content script on http and https pages: shows the video button over videos that play, shows short messages, and notices the Alt key so an Alt+click download stays in the browser. It reads nothing else and sends nothing anywhere.

**Remote code:** No. All code is in the package.

**Data usage:** The extension does not collect or transmit user data. Links the user sends go only to the Rustium Downloader app on the same computer. Tick none of the data types. Certify: not sold, not used for unrelated purposes, not used for credit.
