/* Version 1 "Classic": the settings screen (§9.7, P.3): pages, search and
   "reset to defaults" per setting and for all. */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;
  S.setPage = S.setPage || "general";
  const DEF = {
    autostart: true, dayStart: "4", notify: true, theme: "system", openLevel: "compact", fitActive: false, timeFmt: "words",
    afkApps: 180, afkBrowser: 300, afkGames: 600, passiveCap: 3, popupSec: true, sessionRule: "keep", keepMin: 5,
    ovOn: true, ovShown: true, hotkey: "Ctrl+Shift+O", layout: "combined", corner: "top_right", ovSec: true, opacity: 85, autoHide: "off",
    wA: false, wB: true, wC: false, wD: false,
    mBrowser: true, mVideo: true, mSound: true, mMic: true, mFull: true, mPad: true, mBg: true, mOverlay: true, mReports: true,
  };
  S.set = Object.assign({}, DEF, S.set);
  const PAGES = [["general", "General"], ["overlay", "Overlay"], ["tracking", "Tracking"], ["modules", "Modules"], ["data", "Data"], ["about", "About"]];

  /* One setting row: label, help, control, and "Reset" once changed. */
  function row(key, label, help, control) {
    const changed = key && JSON.stringify(S.set[key]) !== JSON.stringify(DEF[key]);
    return `<div class="set-row" data-search="${DS.esc((label + " " + help).toLowerCase())}"><div class="grow"><b>${label}</b>${help ? `<div class="faint">${help}</div>` : ""}</div>
      ${changed ? `<button class="link-btn" data-act="set-reset" data-k="${key}">Reset</button>` : ""}${control}</div>`;
  }
  const sw = (k) => `<span class="switch"><input type="checkbox" data-set="${k}" ${S.set[k] ? "checked" : ""}><span></span></span>`;
  const sel = (k, opts) => `<select data-set="${k}">${opts.map(([v, l]) => `<option value="${v}" ${String(S.set[k]) === String(v) ? "selected" : ""}>${l}</option>`).join("")}</select>`;
  const num = (k, unit, min, max) => `<span class="row"><input type="number" data-set="${k}" value="${S.set[k]}" min="${min}" max="${max}" style="width:84px"><span class="faint">${unit}</span></span>`;

  function general() {
    const hours = [...Array(7).keys()].map((h) => [String(h), `${String(h).padStart(2, "0")}:00`]);
    const theme = row("theme", "Theme", "Follows the Windows app mode by default.", sel("theme", [["system", "Follow Windows"], ["dark", "Dark"], ["light", "Light"]]));
    return `${V.lookCard(theme)}<section class="card"><h2 class="card-title">Start and display</h2>
      ${row("autostart", "Start with Windows", "Starts minimized to the tray.", sw("autostart"))}
      ${row("seconds", "Show seconds", "Every duration on the dashboard shows seconds; live ones tick.", `<span class="switch"><input type="checkbox" data-proto="seconds" ${S.seconds ? "checked" : ""}><span></span></span>`)}
      ${row("openLevel", "Dashboard opens in", "The level the dashboard starts with.", sel("openLevel", [["compact", "Compact"], ["intermediate", "Intermediate"], ["detailed", "Detailed"]]))}
      ${row("fitActive", "Fit the day strip to active hours", "Otherwise it shows the whole day.", sw("fitActive"))}
      ${row("timeFmt", "Time format", "", sel("timeFmt", [["words", "3 h 20 min"], ["clock", "3:20"]]))}</section>
      <section class="card"><h2 class="card-title">Days and reports</h2>
      ${row("dayStart", "The day starts at", "Time before it belongs to the day before. Also starts the week on Monday.", sel("dayStart", hours))}
      ${row("notify", "Notify when the weekly report is ready", "A local notification on the first open after Sunday.", sw("notify"))}</section>`;
  }

  function overlay() {
    const widget = (k, name, items) => `<div class="widget-row"><span class="switch"><input type="checkbox" data-set="${k}" ${S.set[k] ? "checked" : ""}><span></span></span><div class="grow"><b>${name}</b><div class="row">${items.map((i) => `<span class="chip">${DS.icon("check", 12)}${i}</span>`).join("")}</div></div>
      <button class="btn icon-btn" aria-label="Move up">↑</button><button class="btn icon-btn" aria-label="Move down">↓</button></div>`;
    const cats = S.catsOn ? widget("wD", "D · Categories", ["top 3", "bars", "today's total"]) : "";
    return `<section class="card"><h2 class="card-title">Overlay</h2>
      ${row("ovOn", "Overlay", "Small always-on-top panels over any app. Nothing is injected into games.", sw("ovOn"))}
      ${row("ovShown", "Shown now", "The hotkey toggles it.", sw("ovShown"))}
      ${row("hotkey", "Hotkey", "", `<input type="text" data-set="hotkey" value="${DS.esc(S.set.hotkey)}" style="width:140px">`)}
      <p class="note warn">${DS.icon("info", 16)}<span>Ctrl+Shift+O is held by another app. Pick another shortcut, or switch the overlay here.</span></p>
      ${row("layout", "Layout", "Combined: one panel. Separate: a panel per widget.", sel("layout", [["combined", "Combined"], ["separate", "Separate"]]))}
      ${row("corner", "Position", "16 px from the corner of the screen the app in front is on.", `<span class="row">${sel("corner", [["top_left", "Top left"], ["top_right", "Top right"], ["bottom_left", "Bottom left"], ["bottom_right", "Bottom right"]])}<button class="btn" data-go="overlay">${DS.icon("move", 14)}Move…</button></span>`)}
      ${row("opacity", "Opacity", "Fades the panel, never the text.", `<span class="row"><input type="range" min="30" max="100" data-set="opacity" value="${S.set.opacity}"><span class="faint">${S.set.opacity} %</span></span>`)}
      ${row("autoHide", "Auto-hide", "", sel("autoHide", [["off", "Never"], ["games", "Show only over games"]]))}
      ${row("ovSec", "Show seconds", "The session clock always has seconds.", sw("ovSec"))}</section>
      <section class="card"><h2 class="card-title">Widgets</h2>${widget("wA", "A · Mini pill", ["app", "session", "AFK"])}${widget("wB", "B · Card", ["state", "session", "bar", "today", "app today"])}${widget("wC", "C · Blocks", ["app", "browser", "games", "apps", "today"])}${cats}</section>
      <section class="card"><h2 class="card-title">Session</h2>
      ${row("sessionRule", "When does a session restart?", "AFK never restarts it; Away always does.", sel("sessionRule", [["keep", "Keep it through short breaks"], ["restart", "On every switch"]]))}
      ${S.set.sessionRule === "keep" ? row("keepMin", "Break that keeps the session", "", num("keepMin", "min", 1, 30)) : ""}
      <p class="faint">Exclusive fullscreen is not supported: the game owns the screen there. Use borderless windowed mode.</p></section>`;
  }

  function tracking() {
    const apps = Object.values(DS.apps).filter((a) => a.kind !== "browser");
    const appRows = apps.map((a) => `<div class="app-rule"><b>${a.name}</b> <span class="faint mono">${a.exe}</span><div class="row"><label class="field">Kind<select><option>Automatic (${a.kind === "game" ? "Game" : "App"})</option><option>App</option><option>Game</option></select></label>
      <label class="field">AFK after<input type="number" placeholder="${a.kind === "game" ? S.set.afkGames : S.set.afkApps}" style="width:90px"></label><label class="field">Passive<select><option>Default (sound counts)</option><option>Always passive</option><option>Never passive</option></select></label></div></div>`).join("");
    const browsers = DS.browsers.map((b) => `<tr><td><b>${b.name}</b></td><td><span class="chip ${b.state === "Connected" ? "ok" : ""}"><i class="dot ${b.state === "Connected" ? "" : "paused"}"></i>${b.state}</span></td>
      <td class="faint">${b.state === "Connected" ? `last message ${b.age} ago · v${b.ver}` : b.reg ? "host key registered" : "host key not registered"}</td></tr>`).join("");
    return `<section class="card"><h2 class="card-title">AFK</h2>
      ${row("afkApps", "Apps", "No input for this long counts as AFK.", num("afkApps", "s", 30, 3600))}${row("afkBrowser", "Browsers", "", num("afkBrowser", "s", 30, 3600))}${row("afkGames", "Games", "", num("afkGames", "s", 30, 3600))}
      ${row("passiveCap", "Passive limit", "Sound or video without input counts as passive at most this long.", num("passiveCap", "h", 1, 24))}</section>
      <section class="card"><div class="card-head"><h2 class="card-title">Apps</h2><span class="grow"></span><input type="search" placeholder="Search apps"></div>${appRows}<button class="link-btn">Show 20 more</button></section>
      <section class="card"><h2 class="card-title">${DS.icon("browser")}Browser extension</h2><table class="table">${browsers}</table>
      <div class="row" style="margin-top:12px"><span class="faint">Extension ID <span class="mono">kfjgjb…pbncfa</span></span><span class="grow"></span><button class="btn">Re-register native host</button></div>
      <ol class="steps"><li>Open <span class="mono">chrome://extensions</span> and turn on Developer mode</li><li>Load unpacked → <span class="mono">C:\\Users\\…\\Activity Tracker\\browser-extension</span></li><li>Allow access on all websites; reload the extension after an update</li></ol>
      <p class="faint">Firefox is not supported yet.</p>${row("popupSec", "Show seconds in the popup", "", sw("popupSec"))}</section>`;
  }

  function modules() {
    const m = (k, name, help, needs) => {
      const blocked = needs && !S.set[needs];
      return row(k, name, blocked ? `Needs ${needs === "mBrowser" ? "Browser" : "Sound"}. ${help}` : help, blocked ? `<span class="chip">off</span>` : sw(k));
    };
    return `<section class="card"><h2 class="card-title">Modules</h2><p class="faint">Off means nothing of it runs and nothing new is recorded. Its old data stays (categories and reports are hidden). A switch works from now on.</p>
      ${m("mBrowser", "Browser", "Sites and pages from the extension.")}${m("mVideo", "Video", "A playing video counts as passive.", "mBrowser")}${m("mSound", "Sound", "App and tab sound counts as passive.")}
      ${m("mMic", "Microphone", "A call counts as passive.")}${m("mFull", "Fullscreen", "")}${m("mPad", "Gamepad", "A controller counts as input.")}${m("mBg", "Background layers", "Watching and listening in the background.", "mSound")}
      ${m("mOverlay", "Overlay", "")}${row("catsOn", "Categories", "Category share, productivity, timeline colors.", `<span class="switch"><input type="checkbox" data-proto="catsOn" ${S.catsOn ? "checked" : ""}><span></span></span>`)}${m("mReports", "Reports", "The weekly report.")}
      ${row(null, "Privacy", "Part of the core: always on.", `<span class="chip">always on</span>`)}</section>`;
  }

  function data() {
    return `<section class="card"><h2 class="card-title">Data</h2>${row(null, "Database", "C:\\Users\\…\\AppData\\Roaming\\com.activitytracker.app\\tracker.db", `<span class="muted">${DS.empty ? "84 KB" : "38.2 MB"}</span>`)}
      ${row(null, "Backups", "Made before every upgrade; the last 5 are kept.", `<button class="btn">Open folder</button>`)}<p class="faint">Nothing ever leaves this PC. No telemetry, no update checks.</p></section>`;
  }
  function about() {
    return `<section class="card about"><h2 class="title">Activity Tracker</h2><p class="muted">Version 0.7.0 · MIT license</p><p>Tracks focused attention on this PC. All data stays local.</p><button class="btn">Show licenses</button></section>`;
  }

  function render() {
    const pages = { general, overlay, tracking, modules, data, about };
    const q = (S.setQuery || "").toLowerCase();
    const body = q ? PAGES.filter(([k]) => k !== "about").map(([k, l]) => `<h3 class="set-group">${l}</h3>${pages[k]()}`).join("") : pages[S.setPage]();
    return `<header class="topbar"><div><h1 class="title">Settings</h1></div><div class="controls"><input type="search" data-set-q placeholder="Search settings" value="${DS.esc(S.setQuery || "")}" style="width:240px"><button class="btn" data-act="set-reset-all">Reset all to defaults</button></div></header>
      <div class="set-layout"><nav class="set-nav">${PAGES.map(([k, l]) => `<button class="nav-item ${!q && S.setPage === k ? "current" : ""}" data-act="set-page" data-v="${k}">${l}</button>`).join("")}</nav><div class="set-body" data-set-body>${body}</div></div>`;
  }

  function mount(root) {
    const q = root.querySelector("[data-set-q]");
    q.addEventListener("input", () => {
      S.setQuery = q.value;
      root.querySelector("[data-set-body]").outerHTML = new DOMParser().parseFromString(render(), "text/html").querySelector("[data-set-body]").outerHTML;
      filter(root);
    });
    filter(root);
    root.addEventListener("change", (e) => {
      const k = e.target.dataset.set;
      if (!k) return;
      S.set[k] = e.target.type === "checkbox" ? e.target.checked : e.target.type === "number" || e.target.type === "range" ? Number(e.target.value) : e.target.value;
      if (k === "theme") S.theme = S.set.theme === "light" ? "light" : "dark";
      V.render();
    });
  }
  function filter(root) {
    const q = (S.setQuery || "").toLowerCase();
    if (!q) return;
    root.querySelectorAll(".set-row").forEach((r) => (r.hidden = !r.dataset.search.includes(q)));
  }

  Object.assign(V.actions, {
    "set-page"(el) {
      S.setPage = el.dataset.v;
      S.setQuery = "";
      V.render();
    },
    "set-reset"(el) {
      S.set[el.dataset.k] = DEF[el.dataset.k];
      V.render();
    },
    "set-reset-all"() {
      V.dialog("Reset all settings?", "<p>Every setting goes back to its default. Your data, categories and privacy rules stay.</p>", [["Cancel"], ["Reset all", () => ((S.set = { ...DEF }), V.render()), "primary"]]);
    },
  });

  V.screens.settings = { render, mount };
})();
