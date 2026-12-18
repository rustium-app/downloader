// "Download all links with Rustium Downloader": a small panel listing the
// page's links (or the selected ones) by type, to tick and send to the app.
// Injected only when asked for, into the frame that was right-clicked.
(() => {
  if (globalThis.__rustiumGrabber) return;
  globalThis.__rustiumGrabber = true;
  const api = globalThis.browser ?? globalThis.chrome;

  const KINDS = [
    ["Videos", "mp4 mkv webm mov avi m4v wmv flv ts m2ts 3gp ogv mpg mpeg"],
    ["Music", "mp3 m4a flac wav ogg opus aac wma aiff"],
    ["Pictures", "jpg jpeg png gif webp avif bmp tif tiff heic svg"],
    ["Documents", "pdf doc docx xls xlsx ppt pptx txt rtf odt ods odp epub csv"],
    ["Programs", "exe msi msix dmg pkg apk deb rpm appimage"],
    ["Archives", "zip rar 7z tar gz tgz bz2 xz zst iso img cab"],
    ["Torrents", "torrent"],
  ].map(([name, exts]) => [name, new Set(exts.split(" "))]);
  const PAGES = "Pages";
  const BLOCKED_HOSTS = /(^|\.)(youtube\.com|youtu\.be|youtube-nocookie\.com|googlevideo\.com)$/i;
  const MOD = /Mac/.test(navigator.platform) ? "\u2318" : "Ctrl+";

  function kindOf(url) {
    if (url.startsWith("magnet:")) return "Torrents";
    let path = "";
    try {
      path = new URL(url).pathname;
    } catch {
      return PAGES;
    }
    const name = path.split("/").pop();
    const dot = name.lastIndexOf(".");
    const ext = dot > 0 ? name.slice(dot + 1).toLowerCase() : "";
    return KINDS.find(([, set]) => set.has(ext))?.[0] ?? PAGES;
  }

  function nameOf(url) {
    if (url.startsWith("magnet:")) {
      const dn = new URLSearchParams(url.slice(url.indexOf("?") + 1)).get("dn");
      return dn || "Magnet link";
    }
    try {
      const u = new URL(url);
      const last = decodeURIComponent(u.pathname.split("/").filter(Boolean).pop() ?? "");
      return last || u.hostname;
    } catch {
      return url;
    }
  }

  function hostOf(url) {
    try {
      return new URL(url).hostname.replace(/^www\./, "");
    } catch {
      return "";
    }
  }

  const TEXT_LINK = /\b(?:https?:\/\/[^\s<>"']+|magnet:\?[^\s<>"']+)/gi;

  // Every web or magnet link on the page, or only those in the selection.
  function collect(mode) {
    const selection = getSelection();
    const inSelection = mode === "selection" && selection && !selection.isCollapsed;
    const here = location.href.split("#")[0];
    const seen = new Map();
    const add = (raw) => {
      let url = (raw ?? "").trim();
      if (!/^(https?:\/\/|magnet:\?)/i.test(url)) return;
      if (!url.startsWith("magnet:")) {
        try {
          url = new URL(url, document.baseURI).href;
          // Store rule: YouTube links are never offered.
          if (BLOCKED_HOSTS.test(new URL(url).hostname)) return;
        } catch {
          return;
        }
        if (url.split("#")[0] === here) return;
      }
      if (!seen.has(url)) seen.set(url, { url, kind: kindOf(url), name: nameOf(url), host: hostOf(url) });
    };
    for (const a of document.querySelectorAll("a[href], area[href]")) {
      if (!inSelection || selection.containsNode(a, true)) add(a.href);
    }
    if (inSelection) {
      for (const match of selection.toString().matchAll(TEXT_LINK)) add(match[0]);
    } else {
      for (const m of document.querySelectorAll("video[src], audio[src], source[src]")) add(m.src);
    }
    return [...seen.values()];
  }

  const CSS = `
    :host { all: initial; }
    .panel { position: fixed; top: 16px; right: 16px; width: 380px; max-height: min(640px, calc(100vh - 32px));
      display: flex; flex-direction: column; z-index: 2147483647; color: #F2F2F5; background: #000;
      border: 1px solid #1E1E24; border-radius: 12px; overflow: hidden;
      box-shadow: 0 12px 40px rgba(0,0,0,.6), 0 0 0 1px rgba(255,255,255,.02);
      font: 400 12px/1.3 "Segoe UI Variable Text", "Segoe UI", -apple-system, BlinkMacSystemFont, system-ui, sans-serif;
      animation: in .18s ease; }
    @keyframes in { from { opacity: 0; transform: translateY(-4px); } }
    .line { height: 1px; background: linear-gradient(90deg, #3DF5A7, #22F0E6, #22B8FF, #4D6BFF, #8B5CFF); }
    header { display: flex; align-items: center; gap: 8px; padding: 10px 12px 8px; }
    header h1 { all: unset; flex: 1; font-size: 13px; font-weight: 600; }
    .count { font: 700 16px/1 "Rustium Block", "Segoe UI Variable Display", system-ui, sans-serif; color: #22F0E6; }
    button { all: unset; cursor: pointer; border-radius: 6px; }
    .icon { width: 22px; height: 22px; display: grid; place-items: center; color: #8A8A99; }
    .icon:hover { color: #F2F2F5; background: #15151A; }
    .chips { display: flex; flex-wrap: wrap; gap: 4px; padding: 0 12px 8px; }
    .chip { padding: 3px 8px; border: 1px solid #26262E; color: #B8B8C6; font-size: 11px; }
    .chip.on { border-color: #22B8FF; color: #F2F2F5; background: rgba(34,184,255,.10); }
    .chip:hover { border-color: #3A3A46; }
    ul { list-style: none; margin: 0; padding: 0 4px; overflow: auto; flex: 1; border-top: 1px solid #141418; }
    li { display: flex; align-items: center; gap: 8px; padding: 5px 8px; border-radius: 6px; cursor: pointer; }
    li:hover { background: #0E0E12; }
    li input { margin: 0; accent-color: #22B8FF; }
    .name { flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
    .host { color: #6E6E7C; font-size: 11px; max-width: 110px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
    .tag { color: #8A8A99; font-size: 10px; min-width: 56px; text-align: right; }
    .empty { padding: 18px 12px; color: #8A8A99; }
    footer { display: flex; align-items: center; gap: 6px; padding: 8px 12px; border-top: 1px solid #141418; }
    .ghost { padding: 5px 8px; color: #B8B8C6; }
    .ghost:hover { background: #15151A; color: #F2F2F5; }
    .go { margin-left: auto; padding: 6px 12px; color: #000; font-weight: 600; background: #3DF5A7; }
    .go:hover { background: #22F0E6; }
    .go[disabled] { opacity: .4; cursor: default; }
    .note { padding: 0 12px 8px; color: #F2552C; }
  `;

  let host = null;

  function close() {
    host?.remove();
    host = null;
    removeEventListener("keydown", onKey, true);
  }

  function onKey(e) {
    if (e.key === "Escape") {
      e.stopPropagation();
      close();
    }
  }

  function open(mode) {
    close();
    const links = collect(mode);
    // A selection means the user picked these; on a whole page, start with files ticked.
    const ticked = new Set(links.filter((l) => mode === "selection" || l.kind !== PAGES).map((l) => l.url));
    host = document.createElement("rustium-downloader-links");
    const root = host.attachShadow({ mode: "closed" });
    root.innerHTML = `<style>${CSS}</style>
      <div class="panel" role="dialog" aria-label="Download links with Rustium Downloader">
        <div class="line"></div>
        <header><h1>Download links</h1><span class="count"></span>
          <button class="icon close" title="Close  Esc" aria-label="Close">\u2715</button></header>
        <div class="chips"></div>
        <ul></ul>
        <div class="note" hidden></div>
        <footer>
          <button class="ghost all" title="Tick every link  ${MOD}A">All</button>
          <button class="ghost none" title="Untick every link">None</button>
          <button class="go" title="Send the ticked links to Rustium Downloader  Enter"></button>
        </footer>
      </div>`;
    const $ = (s) => root.querySelector(s);
    const list = $("ul");
    const kinds = [...new Set(links.map((l) => l.kind))].sort(
      (a, b) => (a === PAGES) - (b === PAGES) || a.localeCompare(b)
    );

    function render() {
      $(".count").textContent = String(ticked.size);
      const go = $(".go");
      go.textContent = ticked.size === 1 ? "Download 1 link" : `Download ${ticked.size} links`;
      go.toggleAttribute("disabled", ticked.size === 0);
      const chips = $(".chips");
      chips.replaceChildren(
        ...kinds.map((kind) => {
          const all = links.filter((l) => l.kind === kind);
          const on = all.every((l) => ticked.has(l.url));
          const chip = document.createElement("button");
          chip.className = `chip${on ? " on" : ""}`;
          chip.textContent = `${kind} ${all.length}`;
          chip.title = on ? `Untick all ${kind.toLowerCase()}` : `Tick all ${kind.toLowerCase()}`;
          chip.addEventListener("click", () => {
            for (const l of all) on ? ticked.delete(l.url) : ticked.add(l.url);
            render();
          });
          return chip;
        })
      );
      for (const box of list.querySelectorAll("input")) box.checked = ticked.has(box.value);
    }

    if (!links.length) {
      list.innerHTML = `<div class="empty"></div>`;
      list.firstChild.textContent =
        mode === "selection" ? "No links in the selected text." : "No links on this page.";
    }
    for (const kind of kinds) {
      for (const link of links.filter((l) => l.kind === kind)) {
        const item = document.createElement("li");
        item.title = link.url;
        item.innerHTML = `<input type="checkbox"><span class="name"></span><span class="host"></span><span class="tag"></span>`;
        const box = item.querySelector("input");
        box.value = link.url;
        item.querySelector(".name").textContent = link.name;
        item.querySelector(".host").textContent = link.host;
        item.querySelector(".tag").textContent = link.kind;
        item.addEventListener("click", (e) => {
          if (e.target !== box) box.checked = !box.checked;
          box.checked ? ticked.add(link.url) : ticked.delete(link.url);
          render();
        });
        list.appendChild(item);
      }
    }

    async function send() {
      if (!ticked.size) return;
      const go = $(".go");
      go.setAttribute("disabled", "");
      const reply = await api.runtime.sendMessage({ type: "rustium-grabbed", links: [...ticked] }).catch(() => null);
      if (reply?.ok) {
        close();
        globalThis.__rustiumToast?.(`Sent ${ticked.size === 1 ? "1 link" : `${ticked.size} links`} to Rustium Downloader.`, "done");
      } else {
        const note = $(".note");
        note.hidden = false;
        note.textContent = reply?.message || "Rustium Downloader isn't connected.";
        go.removeAttribute("disabled");
      }
    }

    $(".close").addEventListener("click", close);
    $(".all").addEventListener("click", () => {
      links.forEach((l) => ticked.add(l.url));
      render();
    });
    $(".none").addEventListener("click", () => {
      ticked.clear();
      render();
    });
    $(".go").addEventListener("click", send);
    root.addEventListener("keydown", (e) => {
      if (e.key === "Enter") send();
      if (e.key === "a" && (e.ctrlKey || e.metaKey)) {
        e.preventDefault();
        links.forEach((l) => ticked.add(l.url));
        render();
      }
    });
    addEventListener("keydown", onKey, true);
    (document.fullscreenElement ?? document.documentElement).appendChild(host);
    render();
    $(".go").focus();
  }

  api.runtime.onMessage.addListener((message) => {
    if (message?.type === "rustium-grab") open(message.mode);
  });
  globalThis.__rustiumCollect = collect;
})();
