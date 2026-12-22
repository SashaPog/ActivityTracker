/* Version 1 "Classic": what lives outside the window: the overlay over a game
   (§9.10, widget D of 7.12) and the tray with its menu and widget (§9.8, 7.8). */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;
  const O = (S.ov = { move: false, pos: null, menu: false, widget: true });

  function live() {
    const tot = DS.totals([DS.todayIso]);
    const segs = DS.day(DS.todayIso).segs;
    const last = segs[segs.length - 1];
    const ses = segs.filter((s) => s.app === "aion" && s.s >= 19 * 3600);
    const game = tot.games.find((g) => g.key === "aion") || { a: 0, p: 0, k: 0 };
    return { tot, last, session: ses.reduce((n, s) => n + s.e - s.s, 0), sesAfk: ses.filter((s) => s.st === "k").reduce((n, s) => n + s.e - s.s, 0), game };
  }
  const f = (s) => DS.fmt(s, S.set.ovSec);

  function header(L, withSession) {
    return `<div class="ov-head"><span class="dot" style="background:var(--state-active)"></span><b>Aion 2</b><span class="ov-badge">Active</span>${withSession ? `<span class="ov-clock-s" data-live>${DS.clock(L.session)}</span>` : ""}</div>`;
  }
  const widgets = {
    wA: (L) => `<div class="ov-panel pill"><span class="dot" style="background:var(--state-active)"></span><b>Aion 2</b><span class="ov-clock-s" data-live>${DS.clock(L.session)}</span><span class="muted" data-live>· AFK ${f(L.sesAfk)}</span></div>`,
    wB: (L, first) => {
      const t = L.tot.t;
      return `<div class="ov-panel">${first ? `${header(L, false)}<div class="ov-clock" data-live>${DS.clock(L.session)}</div>` : ""}
        <div class="sbar ov-bar"><i class="active" data-live style="flex:${t.a}"></i><i class="passive" style="flex:${t.p}"></i><i class="afk" style="flex:${t.k}"></i><i class="pending" style="flex:${t.pending}"></i></div>
        ${first ? `<div class="ov-line" data-live>Used today · ${f(t.used)} · AFK ${f(t.k)}</div>` : ""}<div class="ov-line muted" data-live>Aion 2 · played ${f(L.game.a)} · AFK ${f(L.game.k)}</div></div>`;
    },
    wC: (L, first) => {
      const b = L.tot.blockUsed;
      const max = Math.max(b.browser, b.games, b.apps);
      const r = (n, v) => `<div class="ov-row"><span>${n}</span><span data-live>${f(v)}</span></div><div class="ov-mini"><i data-live style="width:${(v / max) * 100}%"></i></div>`;
      return `<div class="ov-panel">${first ? header(L, true) : ""}${r("Browser", b.browser)}${r("Games", b.games)}${r("Apps", b.apps)}${first ? `<div class="ov-line muted" data-live>Used today · ${f(L.tot.t.used)}</div>` : ""}</div>`;
    },
    wD: (L, first) => {
      const share = DS.catShare(L.tot).slice(0, 3);
      const max = share[0].used;
      return `<div class="ov-panel">${first ? header(L, true) : ""}${share.map((c) => `<div class="ov-row"><span><i class="sw" style="background:var(${c.color})"></i> ${c.name}</span><span>${DS.pct(c.used, L.tot.t.used)} %</span></div><div class="ov-mini"><i style="width:${(c.used / max) * 100}%;background:var(${c.color})"></i></div>`).join("")}</div>`;
    },
  };

  function panels(L) {
    const on = ["wA", "wB", "wC", "wD"].filter((k) => S.set[k] && (k !== "wD" || S.catsOn));
    if (!on.length) return "";
    const corner = S.set.corner.replace("_", "-");
    const style = O.pos ? `left:${O.pos[0]}px;top:${O.pos[1]}px` : "";
    if (S.set.layout === "combined") {
      let firstDone = false;
      const html = on.map((k) => {
        const first = !firstDone && k !== "wA";
        if (first || k === "wA") firstDone = true;
        return widgets[k](L, first);
      });
      return `<div class="ov-stack ${O.pos ? "" : corner} ${O.move ? "moving" : ""}" style="${style}" data-ov><div class="ov-fade" style="--ov-op:${S.set.opacity / 100}">${html.join("")}</div>${moveBar()}</div>`;
    }
    return `<div class="ov-stack ${corner} sep">${on.map((k) => `<div class="ov-fade" style="--ov-op:${S.set.opacity / 100}">${widgets[k](L, true)}</div>`).join("")}</div>`;
  }
  const moveBar = () => (O.move ? `<div class="ov-movebar"><span>Drag to place</span><button class="btn primary" data-act="ov-done">Done</button><button class="btn" data-act="ov-cancel">Cancel</button></div>` : "");

  function overlay() {
    const L = live();
    const ctl = (k, l) => `<label><input type="checkbox" data-set="${k}" ${S.set[k] ? "checked" : ""}> ${l}</label>`;
    return `<div class="scene game"><div class="game-hud"><div class="hp"><i></i></div><div class="mp"><i></i></div><div class="skills">${"<i></i>".repeat(8)}</div></div>
      <div class="game-title">AION 2</div>${S.set.ovOn && S.set.ovShown ? panels(L) : ""}
      <div class="scene-ctl"><b>Overlay (§9.10)</b> ${ctl("wA", "A Pill")} ${ctl("wB", "B Card")} ${ctl("wC", "C Blocks")} ${S.catsOn ? ctl("wD", "D Categories") : ""}
      <select data-set="layout"><option value="combined" ${S.set.layout === "combined" ? "selected" : ""}>Combined</option><option value="separate" ${S.set.layout === "separate" ? "selected" : ""}>Separate</option></select>
      <select data-set="corner">${["top_left", "top_right", "bottom_left", "bottom_right"].map((c) => `<option value="${c}" ${S.set.corner === c ? "selected" : ""}>${c.replace("_", " ")}</option>`).join("")}</select>
      <label>Opacity <input type="range" min="30" max="100" data-set="opacity" value="${S.set.opacity}"></label>${ctl("ovSec", "Seconds")}<button class="btn" data-act="ov-move">${DS.icon("move", 14)}Move</button>
      <span class="faint">Ctrl+Shift+O hides it · never takes focus · click-through</span></div></div>`;
  }

  function mountOverlay(root) {
    root.addEventListener("change", (e) => {
      const k = e.target.dataset.set;
      if (!k) return;
      S.set[k] = e.target.type === "checkbox" ? e.target.checked : e.target.type === "range" ? Number(e.target.value) : e.target.value;
      if (k === "corner") O.pos = null;
      V.render();
    });
    const stack = root.querySelector("[data-ov].moving");
    if (!stack) return;
    stack.addEventListener("mousedown", (e) => {
      if (e.target.closest("button")) return;
      const r = stack.getBoundingClientRect();
      const host = root.querySelector(".scene").getBoundingClientRect();
      const dx = e.clientX - r.left;
      const dy = e.clientY - r.top;
      const move = (m) => {
        O.pos = [Math.max(0, m.clientX - host.left - dx), Math.max(0, m.clientY - host.top - dy)];
        Object.assign(stack.style, { left: O.pos[0] + "px", top: O.pos[1] + "px", right: "auto", bottom: "auto" });
        stack.className = "ov-stack moving";
      };
      const up = () => document.removeEventListener("mousemove", move) || document.removeEventListener("mouseup", up);
      document.addEventListener("mousemove", move);
      document.addEventListener("mouseup", up);
    });
  }

  /* ---- tray ---- */
  function tray() {
    const L = live();
    const t = L.tot.t;
    const b = L.tot.blockUsed;
    const tip = `Today: ${DS.fmt(t.used)} used · now: ${S.privateMode ? "Private time" : "Aion 2"}`;
    const menu = O.menu
      ? `<ul class="tray-menu"><li><button data-act="tray-open">Open dashboard</button></li><li><button data-act="tray-widget">Show widget</button></li><li class="sep"></li>
         <li><button>Pause <span class="grow"></span>▸</button><ul class="tray-sub"><li><button data-act="pause" data-min="15">15 min</button></li><li><button data-act="pause" data-min="30">30 min</button></li><li><button data-act="pause" data-min="60">1 h</button></li><li><button data-act="pause">Until resumed</button></li></ul></li>
         <li><button data-act="resume" ${S.pause ? "" : "disabled"}>Resume</button></li><li><button data-act="tray-private">${S.privateMode ? "✓ " : ""}Private mode</button></li><li><button data-act="tray-hide">Hide current app (Aion 2)</button></li><li class="sep"></li><li><button>Quit</button></li></ul>`
      : "";
    const widget = O.widget
      ? `<div class="tray-widget"><div class="tw-head"><span class="muted">Today</span><button class="link-btn" data-act="tray-open">Open dashboard</button></div><div class="big" data-live>${DS.fmt(t.used, S.seconds)}</div>
         <div class="sbar thin"><i class="active" data-live style="flex:${t.a}"></i><i class="passive" style="flex:${t.p}"></i><i class="afk" style="flex:${t.k}"></i></div>
         <div class="tw-blocks"><div><span class="muted">Browser</span><b data-live>${DS.fmt(b.browser)}</b></div><div><span class="muted">Games</span><b data-live>${DS.fmt(L.game.a)}</b></div><div><span class="muted">Apps</span><b data-live>${DS.fmt(b.apps)}</b></div></div>
         <div class="tw-now"><span class="dot live"></span>Now <b>Aion 2</b><span class="muted" data-live>${DS.fmt(L.session)}</span></div></div>`
      : "";
    const icon = S.pause ? "paused" : S.privateMode ? "private" : "";
    return `<div class="scene desk"><div class="desk-note"><h2>Tray (§9.8) and widget (7.8)</h2><p>Hover the icon for the tooltip, right-click it for the menu, click it for the widget. The widget closes when it loses focus.</p>
      <div class="row">${["", "paused", "private"].map((k) => `<span class="chip"><span class="tray-ico ${k}"></span>${k || "tracking"}</span>`).join("")}</div>
      <div class="toast-win"><b>Activity Tracker</b><span>Weekly report ready: ${DS.fmt(DS.weekReport(DS.addDays(DS.monday(DS.todayIso), -7)).cur.t.used)} used last week.</span></div></div>
      ${widget}${menu}<div class="taskbar"><span class="tb-start">${DS.icon("windows", 18)}</span><span class="grow"></span>
      <div class="tray"><span class="tray-other"></span><span class="tray-other"></span><button class="tray-ico ${icon}" data-act="tray-click" aria-label="Activity Tracker"></button><span class="tray-tip" data-live hidden>${tip}</span><span class="tb-clock">21:47<br>19.12.2026</span></div></div></div>`;
  }
  function mountTray(root) {
    const ico = root.querySelector(".tray-ico[data-act]");
    const tip = root.querySelector(".tray-tip");
    ico.addEventListener("mouseenter", () => (tip.hidden = false));
    ico.addEventListener("mouseleave", () => (tip.hidden = true));
    ico.addEventListener("contextmenu", (e) => (e.preventDefault(), (O.menu = !O.menu), (O.widget = false), V.render()));
  }

  Object.assign(V.actions, {
    "ov-move": () => ((O.move = true), V.render()),
    "ov-done": () => ((O.move = false), V.render()),
    "ov-cancel": () => ((O.move = false), (O.pos = null), V.render()),
    "tray-click": () => ((O.widget = !O.widget), (O.menu = false), V.render()),
    "tray-open": () => V.go("dashboard"),
    "tray-widget": () => ((O.widget = true), (O.menu = false), V.render()),
    "tray-private": () => ((S.privateMode = !S.privateMode), (O.menu = false), V.render()),
    "tray-hide": () => ((O.menu = false), V.render(), V.toast("Aion 2 will not be recorded from the next second (an Ignore rule)")),
  });

  V.screens.overlay = { render: overlay, mount: mountOverlay, live: true };
  V.screens.tray = { render: tray, mount: mountTray, live: true };
})();
