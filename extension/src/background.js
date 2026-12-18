// Rustium Downloader extension: right-click entries, catching the browser's
// own downloads, the video button and "Download all links", all handed to
// the Rustium Downloader app through the browser's native messaging (the
// app registers itself with each browser; no network port is opened).
// One file for Chrome, Edge, Brave, Opera, Vivaldi (service worker) and
// Firefox (event page).

const api = globalThis.browser ?? globalThis.chrome;
const HOST = "app.rustium.downloader";
const VERSION = api.runtime.getManifest().version;
const IS_FIREFOX = api.runtime.getURL("").startsWith("moz-extension:");
const APP_PAGE = "https://rustium.app/downloader";

const MENU_ONE = "rustium-download";
const MENU_ALL = "rustium-download-all";

const DEFAULTS = { catchDownloads: true, videoButton: true, offSites: [] };

// File types caught from the browser (the rest stay with the browser).
const CATCH_TYPES = new Set(
  ("3gp 7z aac aiff apk appimage arj avi bin bz2 cab deb dmg epub exe flac flv gz img iso " +
    "m2ts m4a m4v mkv mov mp3 mp4 mpeg mpg msi msix msu ogg ogv opus pdf pkg rar rpm " +
    "tar tgz torrent ts txz wav webm wma wmv xz zip zst").split(" ")
);
const CATCH_MIME = /^(video|audio)\/|^application\/(zip|x-zip-compressed|x-rar|vnd\.rar|x-7z-compressed|x-msdownload|x-msi|x-apple-diskimage|x-iso9660-image|x-bittorrent|vnd\.android\.package-archive|gzip|x-tar|pdf)$/i;
const SMALL = 256 * 1024;

function browserName() {
  if (IS_FIREFOX) return "firefox";
  const brands = (navigator.userAgentData?.brands ?? []).map((b) => b.brand.toLowerCase());
  const ua = navigator.userAgent;
  const has = (word) => brands.some((b) => b.includes(word));
  if (has("edge") || ua.includes("Edg/")) return "edge";
  if (has("opera") || ua.includes("OPR/")) return "opera";
  if (has("brave") || navigator.brave) return "brave";
  if (has("vivaldi")) return "vivaldi";
  if (has("google chrome")) return "chrome";
  return "chromium";
}

// Asks the app. Never throws: a missing or broken app comes back as
// { ok: false, offline: true }.
async function ask(message) {
  try {
    const reply = await api.runtime.sendNativeMessage(HOST, { browser: browserName(), version: VERSION, ...message });
    const ok = !!reply?.ok;
    await setOffline(false);
    return reply ?? { ok, error: "Rustium Downloader didn't answer." };
  } catch (err) {
    await setOffline(true);
    return { ok: false, offline: true, error: String(err?.message ?? err) };
  }
}

async function setOffline(offline) {
  try {
    await api.action.setBadgeText({ text: offline ? "!" : "" });
    if (offline) await api.action.setBadgeBackgroundColor({ color: "#F2552C" });
  } catch {
    // Badges are a nicety.
  }
}

async function settings() {
  const stored = await api.storage.local.get("settings");
  return { ...DEFAULTS, ...(stored.settings ?? {}) };
}

function siteOf(url) {
  try {
    return new URL(url).hostname.replace(/^www\./, "");
  } catch {
    return "";
  }
}

// Store rule: the extension never hands YouTube pages or links to the app.
const BLOCKED_HOSTS = /(^|\.)(youtube\.com|youtu\.be|youtube-nocookie\.com|googlevideo\.com)$/i;

function blockedSite(url) {
  try {
    return BLOCKED_HOSTS.test(new URL(url).hostname);
  } catch {
    return false;
  }
}

function isDownloadable(url) {
  return /^(https?:\/\/|magnet:\?)/i.test(url ?? "") && !blockedSite(url);
}

// Shows a short message in the page (or the toolbar badge where pages
// can't show one, like the browser's own pages).
async function tell(tabId, text, kind = "error") {
  if (tabId == null || tabId < 0) return;
  try {
    await api.tabs.sendMessage(tabId, { type: "rustium-toast", text, kind });
  } catch {
    await setOffline(kind === "error");
  }
}

function failure(reply) {
  if (reply.offline) {
    return "Rustium Downloader isn't connected. Open the app once, or click the Rustium button for help.";
  }
  return reply.error || "Rustium Downloader couldn't take that.";
}

// ---- Right-click entries -------------------------------------------------

async function createMenus() {
  await api.contextMenus.removeAll();
  api.contextMenus.create({
    id: MENU_ONE,
    title: "Download with Rustium Downloader",
    contexts: ["link", "image", "video", "audio"],
  });
  api.contextMenus.create({
    id: MENU_ALL,
    title: "Download all links with Rustium Downloader",
    contexts: ["page", "selection"],
  });
}

api.runtime.onInstalled.addListener(() => {
  createMenus();
  hello();
});
api.runtime.onStartup.addListener(() => {
  createMenus();
  hello();
});

function hello() {
  return ask({ type: "hello" });
}

// What a right-click on a link, picture, video or song hands to the app.
// Exported on globalThis for the automated tests, which call it the way a
// click does.
async function onMenu(info, tab) {
  if (info.menuItemId === MENU_ALL) {
    return grab(tab, info.frameId ?? 0, info.selectionText ? "selection" : "page");
  }
  if (info.menuItemId !== MENU_ONE) return;
  const media = info.mediaType === "video" || info.mediaType === "audio";
  const src = info.srcUrl ?? "";
  // A streamed video has no file address (blob:): hand the page to the
  // app's video flow instead.
  const page = info.frameUrl || info.pageUrl;
  if (media && !info.linkUrl && !isDownloadable(src)) {
    if (blockedSite(page) || blockedSite(tab?.url)) {
      await tell(tab?.id, "This video can't be sent to Rustium Downloader.");
      return { ok: false };
    }
    const reply = await ask({ type: "video", url: page, page: tab?.url });
    if (!reply.ok) await tell(tab?.id, failure(reply));
    return reply;
  }
  const url = info.linkUrl || src;
  if (!isDownloadable(url)) {
    await tell(tab?.id, blockedSite(url) ? "This link can't be sent to Rustium Downloader." : "Only web and magnet links can be downloaded.");
    return { ok: false };
  }
  const reply = await ask({
    type: "add",
    source: "menu",
    links: [{ url, referrer: info.frameUrl || info.pageUrl }],
  });
  if (!reply.ok) await tell(tab?.id, failure(reply));
  return reply;
}
globalThis.rustiumOnMenu = onMenu;
api.contextMenus.onClicked.addListener((info, tab) => {
  onMenu(info, tab);
});

// ---- Download all links ----------------------------------------------------

async function grab(tab, frameId, mode) {
  if (!tab?.id) return { ok: false };
  const open = () => api.tabs.sendMessage(tab.id, { type: "rustium-grab", mode }, { frameId });
  try {
    await open();
    return { ok: true };
  } catch {
    // A tab opened before the extension was added has no page script yet:
    // add it now (the click that asked for this allows it), then ask again.
  }
  try {
    await api.scripting.executeScript({ target: { tabId: tab.id, frameIds: [frameId] }, files: ["content.js", "grabber.js"] });
    await open();
    return { ok: true };
  } catch {
    return { ok: false, error: "This page doesn't allow extensions to read its links." };
  }
}
globalThis.rustiumGrab = grab;

api.commands?.onCommand.addListener(async (command, tab) => {
  if (command !== "grab-links") return;
  const active = tab ?? (await api.tabs.query({ active: true, currentWindow: true }))[0];
  grab(active, 0, "page");
});

// ---- Messages from pages and the popup -------------------------------------

// Alt (Option on a Mac) held while clicking lets that one download go to the
// browser. The page tells us when Alt goes down; the time is kept in session
// storage, which survives the service worker resting.
async function altHeldRecently() {
  const store = api.storage.session ?? api.storage.local;
  const { altAt = 0 } = await store.get("altAt");
  return Date.now() - altAt < 4000;
}

api.runtime.onMessage.addListener((message, sender, respond) => {
  const run = async () => {
    switch (message?.type) {
      case "rustium-alt": {
        const store = api.storage.session ?? api.storage.local;
        await store.set({ altAt: Date.now() });
        return { ok: true };
      }
      case "rustium-video": {
        if (blockedSite(sender.url) || blockedSite(sender.tab?.url)) return { ok: false, message: "This video can't be sent to Rustium Downloader." };
        const reply = await ask({ type: "video", url: sender.url, page: sender.tab?.url });
        return { ...reply, message: reply.ok ? "" : failure(reply) };
      }
      case "rustium-grabbed": {
        const links = (message.links ?? []).filter(isDownloadable).map((url) => ({ url, referrer: sender.url }));
        if (!links.length) return { ok: false, message: "Tick at least one link." };
        const reply = await ask({ type: "add", source: "grabber", links });
        return { ...reply, message: reply.ok ? "" : failure(reply) };
      }
      case "rustium-status":
        return ask({ type: "hello" });
      case "rustium-show":
        return ask({ type: message.browsers ? "browsers" : "show" });
      case "rustium-grab-tab": {
        const [tab] = await api.tabs.query({ active: true, currentWindow: true });
        return grab(tab, 0, "page");
      }
      case "rustium-settings":
        return { settings: await settings(), app: APP_PAGE };
      default:
        return undefined;
    }
  };
  run().then(respond, (err) => respond({ ok: false, error: String(err) }));
  return true;
});

// ---- Catching the browser's downloads --------------------------------------

function extensionOf(path) {
  const name = (path ?? "").split(/[\\/]/).pop().split("?")[0].split("#")[0];
  const dot = name.lastIndexOf(".");
  return dot > 0 ? name.slice(dot + 1).toLowerCase() : "";
}

// Whether a download the browser just started should go to Rustium instead.
// Exported for the automated tests.
async function shouldCatch(item) {
  const prefs = await settings();
  if (!prefs.catchDownloads || item.incognito) return false;
  if (item.byExtensionId && item.byExtensionId === api.runtime.id) return false;
  const url = item.finalUrl || item.url;
  if (!/^https?:\/\//i.test(url)) return false;
  if (blockedSite(url) || blockedSite(item.referrer)) return false;
  const sites = [siteOf(item.referrer), siteOf(url)].filter(Boolean);
  if (sites.some((s) => prefs.offSites.includes(s))) return false;
  if (await altHeldRecently()) return false;
  const size = item.fileSize > 0 ? item.fileSize : item.totalBytes;
  if (size > 0 && size < SMALL) return false;
  let pathname = "";
  try {
    pathname = new URL(url).pathname;
  } catch {
    // Not a parseable address: decide on the file name alone.
  }
  const ext = extensionOf(item.filename) || extensionOf(pathname);
  return CATCH_TYPES.has(ext) || CATCH_MIME.test(item.mime ?? "");
}
globalThis.rustiumShouldCatch = shouldCatch;
globalThis.rustiumBlockedSite = blockedSite;

api.downloads.onCreated.addListener(async (item) => {
  if (item.state && item.state !== "in_progress") return;
  if (!(await shouldCatch(item))) return;
  const url = item.finalUrl || item.url;
  const name = (item.filename ?? "").split(/[\\/]/).pop() || undefined;
  const reply = await ask({ type: "add", source: "caught", links: [{ url, referrer: item.referrer || undefined, file_name: name }] });
  // Only when the app has it does the browser let go: an app that isn't
  // there never costs the user their download.
  if (!reply.ok) return;
  try {
    await api.downloads.cancel(item.id);
    await api.downloads.erase({ id: item.id });
  } catch {
    // Already finished or gone: nothing to tidy up.
  }
});
