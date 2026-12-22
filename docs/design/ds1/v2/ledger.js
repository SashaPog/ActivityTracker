/* Version 2 "Ledger": how its screens differ from version 1. A screen is a
   rail and one column of sections under rules; behaviour comes from v1. */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;
  const wrap = (rail, body) => `<div class="lg-wrap">${rail}<div class="lg-body">${body}</div></div>`;
  /* Splits a version 1 screen into its header and the rest. */
  function parts(html) {
    const i = html.indexOf("</header>") + 9;
    return [html.slice(0, i), html.slice(i)];
  }

  /* ---- the summary as a table ---- */
  V.hasStrip = () => false; /* the rail replaces the strip */
  const WHEN = { week: "this week", month: "this month", custom: "in this period" };

  function mainNumber(used) {
    const live = S.range === "day" && S.iso === DS.todayIso;
    const [, words, sec] = DS.fmt(used, true).match(/^(.*?)(?: (\d+\u00a0s))?$/);
    return `<div class="lead-num" data-live>${words}${live && sec ? ` <small>${sec}</small>` : ""}</div>`;
  }
  const MEANS = { active: "you typed or used the mouse", passive: "a video or a call, hands off", afk: "left open, nobody there" };
  V.summaryCard = function (tot) {
    const t = tot.t;
    const when = S.range !== "day" ? WHEN[S.range] : S.iso === DS.todayIso ? "today" : "this day";
    const rows = [["active", "Active", t.a + t.pending], ["passive", "Passive", t.p], ["afk", "AFK", t.k]]
      .map(([cls, name, v]) => `<tr><th scope="row" title="${MEANS[cls]}"><i class="sw ${cls}"></i>${name}<small>${MEANS[cls]}</small></th><td class="sum-bar"><i class="${cls}" data-live style="width:${t.used ? (v / t.used) * 100 : 0}%"></i></td><td data-live>${DS.fmt(v)}</td><td class="muted" data-live>${DS.pct(v, t.used)} %</td></tr>`)
      .join("");
    const top = [...tot.browser, ...tot.apps, ...tot.games].sort((a, b) => b.used - a.used)[0];
    const most = top ? `<p class="most">Most of it: <b>${DS.esc(top.name)}</b>, ${DS.fmt(top.used)}</p>` : "";
    return `<section class="card lead"><h2>At the PC ${when}</h2>${mainNumber(t.used)}${most}
      <table class="sum">${rows}</table><p class="faint">Not counted: ${DS.fmt(t.w + t.d)} with the PC locked, asleep or on the empty desktop.</p></section>`;
  };

  /* ---- blocks: three rows each, and what a block is in plain words ---- */
  V.compactRows = { browser: 3, apps: 3, games: 3 };
  const ABOUT = { browser: "Sites you had open in front", apps: "Programs you worked in" };
  const classicBlock = V.block;
  V.block = (b, tot) =>
    classicBlock(b, tot)
      .replace('<div class="sub">used</div>', `<div class="sub">${ABOUT[b]}</div>`)
      .replace(/<div class="sub" data-live>played · open ([^<]*)<\/div>/, '<div class="sub" data-live>Time you really played; the game was open for $1</div>');

  /* ---- the first look: shown until "Got it" ---- */
  const GUIDE = [
    ["Left: your day", "It runs from morning to night. Click a part to see what was in it."],
    ["Right: where the time went", "The big number is all your time. Below it are sites, programs and games, each with the longest first."],
    ["Top: how much you see", "Compact is the short version. Detailed adds pages, window titles and charts."],
  ];
  const guide = () => (S.guideOff ? "" : `<section class="card guide"><div class="card-head"><h2 class="card-title">How to read this page</h2><span class="grow"></span><button class="btn primary" data-act="guide">Got it</button></div><div class="guide-parts">${GUIDE.map(([h, p]) => `<div><b>${h}</b><p>${p}</p></div>`).join("")}</div></section>`);
  V.actions.guide = (el) => {
    S.guideOff = !el.dataset.on;
    V.render();
    if (el.dataset.on) V.toTop();
  };

  /* ---- the Now bar: what plays behind the window in front ---- */
  const classicNow = V.nowBar;
  V.nowBar = function () {
    const behind = V.nowSeg() && DS.day(DS.todayIso).bg.find((b) => b.e >= DS.nowSec());
    const [icon, word] = behind ? V.BEHIND[behind.kind] : [];
    const text = behind ? `${DS.icon(icon, 15)}Background: ${DS.esc(behind.site)} · ${word}` : "";
    return classicNow().replace(/<span class="right">.*?<\/span>/, `<span class="right">${text}</span>`);
  };

  /* ---- dashboard ---- */
  const classicDashboard = V.screens.dashboard.render;
  function dashboard() {
    const isos = DS.rangeDays(S.range, S.iso);
    const tot = DS.totals(isos, S.level === "detailed" ? { state: S.filter } : null);
    if (DS.empty || (!tot.t.used && !tot.t.w)) return classicDashboard();
    const stretch = S.range === "day" ? V.stretchCard(S.iso) : "";
    if (S.level === "detailed") return V.header({ levels: true }) + wrap(V.rail(isos), guide() + stretch + V.nowBar() + V.detailed(tot, isos));
    const blocks = ["browser", "apps", "games"].map((b) => V.block(b, tot)).join("");
    const extras = S.level === "intermediate" ? V.productivity(tot) : "";
    return V.header({ levels: true }) + wrap(V.rail(isos), guide() + stretch + V.summaryCard(tot) + V.nowBar() + blocks + V.shareCard(tot) + extras + V.background(tot));
  }
  V.screens.dashboard.render = dashboard;

  /* ---- weekly report ---- */
  const classicReport = V.screens.reports.render;
  V.screens.reports.render = function () {
    const [head, body] = parts(classicReport());
    return DS.empty ? head + body : head + wrap(V.weeksRail(), body);
  };

  /* ---- categories: the cards become the rail ---- */
  const classicOverview = V.catsOverview;
  V.catsOverview = () => `<div class="lg-wrap cats-wrap">${classicOverview()}</div>`;

  /* ---- privacy: an index of the page on the rail ---- */
  const privacy = V.screens.privacy;
  const classicPrivacy = { render: privacy.render, mount: privacy.mount };
  privacy.render = function () {
    const [head, body] = parts(classicPrivacy.render());
    return head + wrap(`<aside class="card rail-list index"></aside>`, body);
  };
  privacy.mount = function (root) {
    classicPrivacy.mount(root);
    const titles = [...root.querySelectorAll(".lg-body .card-title")];
    const index = root.querySelector(".index");
    index.innerHTML = `<h2 class="card-title">On this page</h2>` + titles.map((h, i) => `<button data-i="${i}"><b>${DS.esc(h.textContent)}</b></button>`).join("");
    index.addEventListener("click", (e) => {
      const b = e.target.closest("[data-i]");
      if (b) titles[b.dataset.i].scrollIntoView({ block: "start", behavior: "smooth" });
    });
  };
})();
