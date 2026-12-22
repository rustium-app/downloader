// Rustium Downloader extension, in every page: the small video button over
// videos that play, short messages, and noticing Alt (Option on a Mac) so
// an Alt+click download stays with the browser.
(() => {
  if (globalThis.__rustiumContent) return;
  globalThis.__rustiumContent = true;
  const api = globalThis.browser ?? globalThis.chrome;
  const TOP = window === window.top;

  // The Downloader mark (the logo file's drawing, at small size). Each copy
  // gets its own gradient ids: a hidden copy's gradients would blank the rest.
  let marks = 0;
  const MARK = () => {
    const n = ++marks;
    return `<svg viewBox="0 0 410 560" width="10" height="14" aria-hidden="true"><defs><linearGradient id="rg${n}a" gradientUnits="userSpaceOnUse" x1="-34.5" y1="168.32" x2="444.5" y2="391.68"><stop offset="0" stop-color="#FCD567"/><stop offset="0.315" stop-color="#E58A32"/><stop offset="0.63" stop-color="#C0493A"/><stop offset="0.84" stop-color="#AA2E49"/></linearGradient><linearGradient id="rg${n}b" gradientUnits="userSpaceOnUse" x1="269.78" y1="451.92" x2="390.22" y2="508.08"><stop offset="0" stop-color="#E94E81"/><stop offset="1" stop-color="#FEA9B0"/></linearGradient></defs><path d="M330 30L330 80L380 80L380 330L330 330L330 430L230 430L230 380L130 380L130 530L30 530L30 30ZM130 130L130 280L280 280L280 130Z" fill="url(#rg${n}a)" fill-rule="evenodd"/><path d="M280 530L280 430L380 430L380 530Z" fill="url(#rg${n}b)"/></svg>`;
  };

  const CSS = `
    :host { all: initial; }
    .layer { position: fixed; inset: 0; pointer-events: none; z-index: 2147483647;
      font: 500 12px/1.2 "Segoe UI Variable Text", "Segoe UI", -apple-system, BlinkMacSystemFont, system-ui, sans-serif; }
    .video { position: fixed; pointer-events: auto; display: none; align-items: center; gap: 6px;
      height: 26px; padding: 0 10px 0 8px; border-radius: 8px; color: #F2F2F5; cursor: pointer;
      border: 1px solid transparent;
      background: linear-gradient(rgba(0,0,0,.88), rgba(0,0,0,.88)) padding-box,
        linear-gradient(90deg, #3DF5A7, #22F0E6, #22B8FF, #4D6BFF, #8B5CFF) border-box;
      box-shadow: 0 0 12px rgba(34,184,255,.25); opacity: 0; transition: opacity .16s ease; }
    .video.on { display: inline-flex; opacity: 1; }
    .video:hover { box-shadow: 0 0 16px rgba(61,245,167,.35); }
    .toast { position: fixed; right: 16px; bottom: 16px; max-width: 340px; pointer-events: auto;
      display: flex; align-items: flex-start; gap: 8px; padding: 10px 12px; border-radius: 8px;
      background: #0A0A0C; color: #F2F2F5; border: 1px solid #222228; border-left: 2px solid #84E15A;
      box-shadow: 0 6px 24px rgba(0,0,0,.5); opacity: 0; transform: translateY(4px);
      transition: opacity .18s ease, transform .18s ease; }
    .toast.on { opacity: 1; transform: none; }
    .toast.error { border-left-color: #F2552C; }
    .toast p { margin: 0; flex: 1; line-height: 1.35; }
    .toast button { all: unset; cursor: pointer; color: #8A8A99; padding: 0 2px; }
    .toast button:hover { color: #F2F2F5; }
  `;

  let root = null;
  let layer = null;
  function ui() {
    if (layer?.isConnected) return layer;
    const host = document.createElement("rustium-downloader-ui");
    root = host.attachShadow({ mode: "closed" });
    root.innerHTML = `<style>${CSS}</style><div class="layer"></div>`;
    layer = root.querySelector(".layer");
    (document.fullscreenElement ?? document.documentElement).appendChild(host);
    return layer;
  }

  // ---- Short messages ------------------------------------------------------

  let toastTimer = 0;
  function toast(text, kind = "error") {
    const where = ui();
    where.querySelector(".toast")?.remove();
    const box = document.createElement("div");
    box.className = `toast ${kind}`;
    box.setAttribute("role", "status");
    box.innerHTML = `${MARK()}<p></p><button title="Close">\u2715</button>`;
    box.querySelector("p").textContent = text;
    box.querySelector("button").addEventListener("click", () => box.remove());
    where.appendChild(box);
    requestAnimationFrame(() => box.classList.add("on"));
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => box.remove(), kind === "error" ? 7000 : 2500);
  }

  api.runtime.onMessage.addListener((message) => {
    if (message?.type === "rustium-toast" && TOP) toast(message.text, message.kind);
  });

  // ---- Alt+click stays with the browser --------------------------------------

  let altSent = 0;
  function altDown() {
    if (Date.now() - altSent < 1000) return;
    altSent = Date.now();
    api.runtime.sendMessage({ type: "rustium-alt" }).catch(() => {});
  }
  addEventListener("keydown", (e) => e.key === "Alt" && altDown(), true);
  addEventListener("mousedown", (e) => e.altKey && altDown(), true);

  // ---- The video button ------------------------------------------------------

  // Store rule: no video button on YouTube, nor in YouTube players embedded in other pages.
  const BLOCKED = /(^|\.)(youtube\.com|youtu\.be|youtube-nocookie\.com)$/i.test(location.hostname);
  let enabled = !BLOCKED;
  api.storage.local.get("settings").then((s) => (enabled = !BLOCKED && (s.settings?.videoButton ?? true)));
  api.storage.onChanged.addListener((changes) => {
    if (changes.settings) enabled = !BLOCKED && (changes.settings.newValue?.videoButton ?? true);
    if (!enabled) hide();
  });

  const videos = document.getElementsByTagName("video");
  let button = null;
  let current = null;
  let hideTimer = 0;
  let overButton = false;

  function playing(v) {
    return v.currentTime > 0 || !v.paused || v.readyState >= 1 || (v.duration > 0 && isFinite(v.duration));
  }

  function makeButton() {
    const b = document.createElement("div");
    b.className = "video";
    b.setAttribute("role", "button");
    b.title = "Download this video with Rustium Downloader";
    b.innerHTML = `${MARK()}<span>Download video</span>`;
    const stop = (e) => {
      e.stopPropagation();
      e.preventDefault();
    };
    for (const type of ["pointerdown", "mousedown", "mouseup", "dblclick"]) b.addEventListener(type, stop);
    b.addEventListener("click", async (e) => {
      stop(e);
      hide();
      const reply = await api.runtime.sendMessage({ type: "rustium-video" }).catch(() => null);
      if (reply?.ok) toast("Sent to Rustium Downloader.", "done");
      else toast(reply?.message || "Rustium Downloader isn't connected.");
    });
    b.addEventListener("mouseenter", () => (overButton = true));
    b.addEventListener("mouseleave", () => {
      overButton = false;
      scheduleHide();
    });
    return b;
  }

  function place(v) {
    const r = v.getBoundingClientRect();
    if (!button?.isConnected) {
      button = makeButton();
      ui().appendChild(button);
    }
    const width = button.offsetWidth || 128;
    button.style.left = `${Math.max(8, Math.min(r.right, innerWidth) - width - 10)}px`;
    button.style.top = `${Math.max(8, r.top + 10)}px`;
    button.classList.add("on");
    current = v;
    clearTimeout(hideTimer);
  }

  function hide() {
    button?.classList.remove("on");
    current = null;
  }

  function scheduleHide() {
    clearTimeout(hideTimer);
    hideTimer = setTimeout(() => !overButton && hide(), 1500);
  }

  let pending = false;
  addEventListener(
    "mousemove",
    (e) => {
      if (!enabled || !videos.length || pending) return;
      pending = true;
      requestAnimationFrame(() => {
        pending = false;
        const hit = Array.from(videos).find((v) => {
          const r = v.getBoundingClientRect();
          return r.width >= 240 && r.height >= 135 && e.clientX >= r.left && e.clientX <= r.right &&
            e.clientY >= r.top && e.clientY <= r.bottom && playing(v);
        });
        if (hit) place(hit);
        else if (current && !overButton) scheduleHide();
      });
    },
    { capture: true, passive: true }
  );

  // In full screen only the full-screen element shows: move the layer there.
  document.addEventListener("fullscreenchange", () => {
    const host = root?.host;
    if (!host) return;
    const target = document.fullscreenElement;
    (target && target.tagName !== "VIDEO" ? target : document.documentElement).appendChild(host);
    hide();
  });

  globalThis.__rustiumToast = toast;
})();
