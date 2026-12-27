/* Version 1 "Classic": the Detailed dashboard (§9.2, 7.5) and the empty
   database screen. */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;
  const NAMES = { browser: "Browser", games: "Games", apps: "Apps" };
  const PAGE = 8;

  function children(r, b) {
    if (b === "games") {
      const ses = DS.gameSessions(DS.rangeDays(S.range, S.iso)).filter((x) => x.app === r.key);
      return ses
        .map((x) => `<li class="tl-row"><span class="name">${S.range === "day" ? "" : DS.shortDate(x.iso) + " · "}${DS.hhmm(x.s)}–${DS.hhmm(x.e)} <span class="muted">· open ${DS.fmt(x.e - x.s)}</span></span>
          <span class="time">${DS.fmt(x.a)} played <small>· passive ${DS.fmt(x.p)} · AFK ${DS.fmt(x.k)}</small></span><span class="bar"><i style="width:${((x.a / (x.e - x.s)) * 100).toFixed(1)}%"></i></span></li>`)
        .join("");
    }
    const kids = [...r.children.values()].sort((a, b2) => b2.used - a.used);
    const max = kids[0] ? kids[0].used : 0;
    const now = V.nowSeg();
    return kids.map((k) => V.row(k, { max, noTile: true, now: now && DS.label(now).key === r.key && now.title === k.name })).join("");
  }

  V.detailedBlock = function (b, tot, all) {
    const rows = tot[b];
    const shown = all ? rows.length : PAGE;
    const now = V.nowSeg();
    const nowKey = now && DS.label(now).key;
    const max = rows[0] ? rows[0].used : 0;
    const list = rows
      .slice(0, shown)
      .map((r) => {
        const key = b + ":" + r.key;
        const canOpen = r.kind !== "alias" && r.kind !== "private";
        const time = b === "games" ? `${DS.fmt(r.a, S.seconds)} played <small>· AFK ${DS.fmt(r.k, S.seconds)}</small>` : null;
        const head = V.row(r, { max, chev: canOpen, open: S.open[key], key, now: r.key === nowKey, time });
        return head + (S.open[key] && canOpen ? `<li><ul class="kids">${children(r, b)}</ul></li>` : "");
      })
      .join("");
    const more = rows.length > shown ? `<button class="link-btn tl-more" data-act="more" data-kind="${b}">+ ${rows.length - shown} more</button>` : "";
    if (all) return `<ul class="tl">${list}</ul>`;
    const empty = rows.length ? "" : `<p class="sub">${S.filter ? "No time in this state." : "Nothing in this range."}</p>`;
    const used = b === "games" ? tot.games.reduce((s, r) => s + r.a, 0) : tot.blockUsed[b];
    return `<section class="card block wide" data-b="${b}"><div class="card-head"><h2 class="card-title">${DS.icon(b)}${NAMES[b]}</h2><span class="grow"></span>
      <span class="big small-big" data-live>${DS.fmt(used, S.seconds)}</span><span class="muted">${b === "games" ? "played" : S.filter ? V.STATE_NAME[S.filter].toLowerCase() : "used"}</span>
      <button class="btn icon-btn" data-act="block-menu" data-b="${b}" aria-label="${NAMES[b]} options">${DS.icon("more", 16)}</button></div>
      <ul class="tl">${list}</ul>${more}${empty}</section>`;
  };

  function filterBar() {
    const opts = [["null", "All states"], ["a", "Active"], ["p", "Passive"], ["k", "AFK"]];
    const cur = S.filter || "null";
    const hint = S.filter ? `The lists show only ${V.STATE_NAME[S.filter]} time: what that time was spent on.` : "Choose a state to see what its time was spent on.";
    return `<div class="filterbar"><span class="muted">Show time</span><div class="seg">${opts
      .map(([v, l]) => `<button data-act="set" data-key="filter" data-val="${v}" aria-pressed="${cur === v}">${v !== "null" ? `<i class="sw ${V.STATE[v]}"></i>` : ""}${l}</button>`)
      .join("")}</div><span class="faint">${hint}</span></div>`;
  }

  V.detailed = function (tot, isos) {
    const strip = !V.hasStrip() ? "" : `<section class="card"><div class="card-head"><h2 class="card-title">${S.range === "day" ? "Day timeline" : "Day by day"}</h2><span class="grow"></span><button class="link-btn" data-go="timeline">Minute by minute →</button></div>${S.range === "day" ? V.dayStrip(S.iso) : V.weekStrips(isos)}</section>`;
    const all = DS.totals(isos);
    return `${filterBar()}<div class="grid ${S.catsOn ? "g-sum" : ""}">${V.summaryCard(all)}${V.shareCard(tot)}</div>${strip}
      <div class="grid lists">${["browser", "games", "apps"].map((b) => V.detailedBlock(b, tot)).join("")}</div>
      ${V.productivity(tot)}${V.statsCards(isos, all.t.used)}${V.background(all)}`;
  };

  V.actions.more = (el) => {
    const b = el.dataset.kind;
    const tot = DS.totals(DS.rangeDays(S.range, S.iso));
    V.longList(`All ${NAMES[b].toLowerCase()}`, V.detailedBlock(b, tot, true));
  };

  /* ---- the empty database: the first start ---- */
  V.welcome = function () {
    const strip = `<div class="strip"><i class="nodata" style="left:0;width:${(((8 * 3600) / 86400) * 100).toFixed(2)}%"></i></div>`;
    return `<section class="card welcome"><div class="welcome-text"><h2 class="title">Tracking has started</h2>
      <p class="muted">Activity Tracker now notes which window is in front and whether you are active, passive or away. Everything stays on this PC. Your first minutes show here in a moment.</p></div>
      <div class="welcome-zero"><div class="muted">Used today</div><div class="big summary">0 s</div><div class="sbar"><i class="pending" style="flex:1"></i></div>${strip}<div class="faint">The strip fills in as the day goes on.</div></div></section>
      <div class="grid g3">
        <section class="card step"><span class="step-n">1</span><h3>It runs in the tray</h3><p class="muted">Closing this window keeps tracking. The tray icon opens it again; Pause and Quit are in its menu.</p></section>
        <section class="card step"><span class="step-n">2</span><h3>Add the browser extension</h3><p class="muted">Without it, browsers count as one app and no site or page is recorded.</p>
          <ol class="steps"><li>Open <span class="mono">chrome://extensions</span></li><li>Turn on <b>Developer mode</b></li><li><b>Load unpacked</b> → the folder <span class="mono">browser-extension</span> next to the app</li></ol>
          <button class="link-btn" data-go="settings" data-page="tracking">Browser setup in Settings →</button></section>
        <section class="card step"><span class="step-n">3</span><h3>Make it yours</h3><p class="muted">Hide sites or apps before they are recorded, set a PIN, or turn on the overlay for games.</p>
          <div class="row"><button class="btn" data-go="privacy">Privacy</button><button class="btn" data-go="settings">Settings</button></div></section></div>`;
  };
})();
