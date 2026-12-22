/* Version 1 "Classic": state, router, left menu, prototype bar, live tick. */
(function () {
  const DS = window.DS;
  const V = (window.V1 = { screens: {} });
  /* Version 2 reuses these scripts and names itself before they load. */
  const PROTO = window.DS_PROTO || { key: "ds1-v1", title: "Version 1 · Classic", defaults: {} };
  const saved = JSON.parse(localStorage.getItem(PROTO.key) || "{}");
  V.S = Object.assign(
    {
      screen: "dashboard", range: "day", iso: DS.todayIso, level: "compact", filter: null, fit: "whole",
      blockLevels: {}, expanded: {}, open: {}, theme: "dark", seconds: true, empty: false, catsOn: true,
      pinSet: true, detailedPin: false, pause: null, privateMode: false,
    },
    PROTO.defaults,
    saved,
    { open: {}, expanded: {} },
  );
  const S = V.S;
  V.save = () => localStorage.setItem(PROTO.key, JSON.stringify({ ...S, open: {}, expanded: {} }));

  const NAV = [
    ["dashboard", "Dashboard"], ["timeline", "Timeline"], ["reports", "Reports"],
    ["categories", "Categories"], ["privacy", "Privacy"], ["settings", "Settings"],
  ];
  const OUTSIDE = [["overlay", "Overlay"], ["tray", "Tray and widget"]];

  function apply() {
    document.documentElement.dataset.theme = S.theme;
    DS.empty = S.empty;
    if (S.custom) DS.custom = S.custom;
    DS.view.catsOn = S.catsOn;
  }

  /* ---- prototype bar ---- */
  function protoBar() {
    const t = (key, label) => `<label><input type="checkbox" data-proto="${key}" ${S[key] ? "checked" : ""}> ${label}</label>`;
    const out = OUTSIDE.map(([k, l]) => `<button data-go="${k}" aria-pressed="${S.screen === k}">${l}</button>`).join("");
    return `<a href="../index.html">← DS.1</a><b>${PROTO.title}</b><span class="sep"></span>
      <button data-theme-toggle>${S.theme === "dark" ? "Dark" : "Light"} theme</button>
      ${t("empty", "Empty database")} ${t("catsOn", "Categories module")} ${t("pinSet", "PIN set (1234)")} ${t("seconds", "Seconds")}
      <span class="grow"></span><span>Outside the window:</span>${out}`;
  }

  /* ---- left menu (§9.1) ---- */
  const LOGO = `<svg width="26" height="26" viewBox="0 0 32 32" aria-hidden="true"><circle cx="16" cy="16" r="12" fill="none" stroke="var(--border)" stroke-width="4"/><path d="M16 4a12 12 0 0 1 12 12" fill="none" stroke="var(--accent)" stroke-width="4" stroke-linecap="round"/></svg>`;
  function nav() {
    const items = NAV.map(([k, label]) => {
      const off = k === "categories" && !S.catsOn;
      const lock = k === "privacy" && S.pinSet && !DS.view.unlocked ? `<span class="lock">${DS.icon("privacy", 14)}</span>` : "";
      return `<li><button class="nav-item ${S.screen === k ? "current" : ""}" data-go="${k}" ${off ? "disabled title='The Categories module is off (Settings → Modules)'" : ""}>${DS.icon(k)}<span>${label}</span>${lock}</button></li>`;
    }).join("");
    return `<div class="brand">${LOGO}Activity Tracker</div><ul>${items}</ul>${V.statusBox()}`;
  }

  V.statusBox = function () {
    let line = `<span class="dot live"></span>Tracking`;
    let btn = `<div class="split"><button class="btn" data-act="pause" data-min="15">Pause 15 min</button><button class="btn" data-act="pause-menu" aria-label="More pause lengths">${DS.icon("down", 14)}</button></div>`;
    if (S.privateMode) line = `<span class="dot private"></span>Private mode · Private time`;
    if (S.pause) {
      line = `<span class="dot paused"></span>${S.pause === "until" ? "Paused until resumed" : `Paused · ${S.pause} min left`}`;
      btn = `<button class="btn" data-act="resume">Resume</button>`;
    }
    if (DS.empty) line = `<span class="dot live"></span>Tracking · first day`;
    return `<div class="status-box"><div class="status-line">${line}</div>${btn}</div>`;
  };

  /* ---- render ---- */
  /* A new wrapper each time, so listeners of the last render go with it. */
  function paint(host, scr) {
    host.innerHTML = `<div class="screen">${scr.render()}</div>`;
    scr.mount && scr.mount(host.firstChild);
  }
  V.render = function () {
    apply();
    V.hideTip();
    document.getElementById("proto").innerHTML = protoBar();
    const outside = OUTSIDE.some(([k]) => k === S.screen);
    document.getElementById("app").hidden = outside;
    document.getElementById("outside").hidden = !outside;
    const scr = V.screens[S.screen] || V.screens.dashboard;
    if (outside) {
      return paint(document.getElementById("outside"), scr);
    }
    document.getElementById("nav").innerHTML = nav();
    paint(document.getElementById("main"), scr);
    V.save();
  };
  /* The timeline shows single days; leaving it brings the period back. */
  function keepRange(screen) {
    if (screen === "timeline" && S.screen !== "timeline") S.rangeBefore = S.range;
    if (screen !== "timeline" && S.screen === "timeline" && S.rangeBefore) S.range = S.rangeBefore;
  }
  V.go = function (screen) {
    keepRange(screen);
    S.screen = screen;
    location.hash = screen;
    document.getElementById("main").scrollTop = 0;
    V.render();
  };

  /* Live tick: render offscreen, copy the text of [data-live] nodes. */
  function tick() {
    const scr = V.screens[S.screen];
    if (!scr || !scr.live || document.querySelector(".scrim")) return;
    const host = S.screen === "overlay" || S.screen === "tray" ? document.getElementById("outside") : document.getElementById("main");
    const fresh = document.createElement("div");
    fresh.innerHTML = scr.render();
    const a = host.querySelectorAll("[data-live]");
    const b = fresh.querySelectorAll("[data-live]");
    if (a.length !== b.length) return;
    a.forEach((el, i) => {
      if (el.innerHTML !== b[i].innerHTML) el.innerHTML = b[i].innerHTML;
      const st = b[i].getAttribute("style");
      if (st !== null && el.getAttribute("style") !== st) el.setAttribute("style", st);
    });
    document.querySelectorAll(".status-box").forEach((el) => (el.outerHTML = V.statusBox()));
  }

  /* ---- global clicks ---- */
  document.addEventListener("click", (e) => {
    const go = e.target.closest("[data-go]");
    if (go && !go.disabled) {
      if (go.dataset.page) S.setPage = go.dataset.page;
      return V.go(go.dataset.go);
    }
    if (e.target.closest("[data-theme-toggle]")) {
      S.theme = S.theme === "dark" ? "light" : "dark";
      return V.render();
    }
    const act = e.target.closest("[data-act]");
    if (act && V.actions[act.dataset.act]) V.actions[act.dataset.act](act, e);
  });
  document.addEventListener("change", (e) => {
    const p = e.target.dataset.proto;
    if (!p) return;
    S[p] = e.target.checked;
    if (p === "pinSet" && !S.pinSet) DS.view.unlocked = false;
    V.render();
  });

  V.actions = {
    pause(el) {
      S.pause = Number(el.dataset.min) || "until";
      V.render();
    },
    resume() {
      S.pause = null;
      V.render();
    },
    "pause-menu"(el) {
      V.menu(el, [["30 min", () => ((S.pause = 30), V.render())], ["1 h", () => ((S.pause = 60), V.render())], ["Until resumed", () => ((S.pause = "until"), V.render())]], "up");
    },
  };

  window.addEventListener("hashchange", () => {
    const k = location.hash.slice(1);
    if (k && k !== S.screen && (V.screens[k] || OUTSIDE.some(([o]) => o === k))) V.go(k);
  });
  window.addEventListener("DOMContentLoaded", () => {
    const k = location.hash.slice(1);
    if (k && V.screens[k]) S.screen = k;
    V.render();
    setInterval(tick, 1000);
  });
})();
