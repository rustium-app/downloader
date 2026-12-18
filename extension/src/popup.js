// The toolbar panel: is the app connected, the catch switches, and actions.
const api = globalThis.browser ?? globalThis.chrome;
const $ = (id) => document.getElementById(id);
const MAC = /Mac/.test(navigator.platform);

let prefs = { catchDownloads: true, videoButton: true, offSites: [] };
let site = "";

async function save() {
  await api.storage.local.set({ settings: prefs });
}

function showStatus(reply) {
  const ok = !!reply?.ok;
  $("status").dataset.state = ok ? "ok" : "off";
  $("status-title").textContent = ok ? "Connected" : "Not connected";
  $("status-detail").textContent = ok
    ? `Rustium Downloader ${reply.version || ""} is ready.`.replace("  ", " ")
    : "Downloads stay with the browser until the app answers.";
  $("help").hidden = ok;
  for (const id of ["grab", "open", "browsers"]) $(id).toggleAttribute("disabled", !ok);
}

async function check() {
  $("status").dataset.state = "checking";
  $("status-title").textContent = "Checking the app";
  showStatus(await api.runtime.sendMessage({ type: "rustium-status" }).catch(() => null));
}

async function init() {
  $("version").textContent = `Extension ${api.runtime.getManifest().version}`;
  $("alt-hint").textContent = `Hold ${MAC ? "Option" : "Alt"} while you click to let the browser download it instead.`;
  const keys = MAC ? "\u2325\u21e7L" : "Alt+Shift+L";
  $("grab").querySelector("kbd").textContent = keys;
  $("grab").title = `Pick links on this page to download  ${keys}`;

  const reply = await api.runtime.sendMessage({ type: "rustium-settings" }).catch(() => null);
  if (reply?.settings) prefs = reply.settings;
  $("get-app").href = reply?.app ?? "https://rustium.app/downloader";

  const [tab] = await api.tabs.query({ active: true, currentWindow: true });
  try {
    const url = new URL(tab?.url ?? "");
    if (/^https?:$/.test(url.protocol)) site = url.hostname.replace(/^www\./, "");
  } catch {
    // The browser's own pages have no site.
  }
  $("site").textContent = site || "this site";
  $("site-row").classList.toggle("disabled", !site || !prefs.catchDownloads);

  $("catch").checked = prefs.catchDownloads;
  $("site-on").checked = !prefs.offSites.includes(site);
  $("video").checked = prefs.videoButton;

  $("catch").addEventListener("change", async (e) => {
    prefs.catchDownloads = e.target.checked;
    $("site-row").classList.toggle("disabled", !site || !prefs.catchDownloads);
    await save();
  });
  $("site-on").addEventListener("change", async (e) => {
    prefs.offSites = prefs.offSites.filter((s) => s !== site);
    if (!e.target.checked) prefs.offSites.push(site);
    await save();
  });
  $("video").addEventListener("change", async (e) => {
    prefs.videoButton = e.target.checked;
    await save();
  });
  $("retry").addEventListener("click", check);
  $("open").addEventListener("click", () => api.runtime.sendMessage({ type: "rustium-show" }).then(() => close()));
  $("browsers").addEventListener("click", () =>
    api.runtime.sendMessage({ type: "rustium-show", browsers: true }).then(() => close())
  );
  $("grab").addEventListener("click", () => api.runtime.sendMessage({ type: "rustium-grab-tab" }).then(() => close()));
  await check();
}

init();
