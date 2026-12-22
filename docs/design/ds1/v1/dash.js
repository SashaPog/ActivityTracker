/* Version 1 "Classic": the dashboard (§9.2), Compact and Intermediate parts. */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;
  const NAMES = { browser: "Browser", games: "Games", apps: "Apps" };
  const LEVELS = ["compact", "intermediate", "detailed"];

  V.compactRows = { browser: 4, games: 0, apps: 0 };
  V.blockLevel = (b) => S.blockLevels[b] || S.expanded[b] || S.level;

  V.nowBar = function () {
    const seg = V.nowSeg();
    if (!seg) return "";
    const lab = DS.label(seg);
    const app = seg.app ? DS.apps[seg.app] : null;
    const state = { a: "Active", p: "Passive", k: "AFK" }[seg.st];
    const segs = DS.day(DS.todayIso).segs;
    let start = seg.s;
    for (let i = segs.length - 2; i >= 0 && segs[i].app === seg.app && segs[i].e === start; i--) start = segs[i].s;
    const what = app && app.kind === "game" ? `${DS.esc(lab.name)} <span class="muted">· game</span>` : DS.esc(lab.name);
    return `<div class="nowbar"><span class="dot live"></span><span class="lbl">Now</span><span class="what">${what}</span><span class="badge">${state}</span>
      <span data-live>${DS.fmt(seg.e - start, S.seconds)}</span><span class="right">last ${DS.PENDING_S} s pending · no input</span></div>`;
  };

  V.summaryCard = function (tot) {
    const t = tot.t;
    const used = t.used;
    const parts = [["a", "active", "Active"], ["p", "passive", "Passive"], ["k", "afk", "AFK"]];
    if (t.pending) parts.push(["pending", "pending", "Pending"]);
    const bar = parts.map(([k, c]) => `<i class="${c}" data-live style="flex:${t[k]}"></i>`).join("");
    const legend = parts
      .map(([k, c, n]) => `<div><div class="lg-name"><i class="sw ${c}"></i>${n}<small class="faint" data-live>${DS.pct(t[k], used)} %</small></div><div class="lg-val" data-live>${DS.fmt(t[k], S.seconds)}</div></div>`)
      .join("");
    const label = S.range === "day" ? (S.iso === DS.todayIso ? "Used today" : "Used this day") : { week: "Used this week", month: "Used this month", custom: "Used in this period" }[S.range];
    return `<section class="card"><div class="muted">${label}</div><div class="big summary" data-live>${DS.fmt(used, S.seconds)}</div>
      <div class="sub">Not counted: away ${DS.fmt(t.w)} · desktop ${DS.fmt(t.d)}</div><div class="sbar">${bar}</div><div class="legend">${legend}</div></section>`;
  };

  V.shareCard = function (tot) {
    if (!S.catsOn) return "";
    const share = DS.catShare(tot);
    const top = share.slice(0, 6);
    const rows = top
      .map((c) => `<li class="share-row"><i class="sw" style="background:var(${c.color})"></i><span>${DS.esc(c.name)}</span><b>${DS.pct(c.used, tot.t.used)} %</b></li>`)
      .join("");
    return `<section class="card share"><div class="card-head"><h2 class="card-title">Categories</h2><span class="grow"></span><button class="link-btn" data-go="categories">What is inside</button></div>
      <div class="share-body">${V.donut(share, tot.t.used, [DS.pct(share[0].used, tot.t.used) + " %", share[0].name])}<ul class="share-list">${rows}</ul></div></section>`;
  };

  /* Strips for a day, or one per day for up to a week. */
  V.hasStrip = () => S.range === "day" || DS.rangeDays(S.range, S.iso).length <= 7;
  function timelineCard() {
    if (!V.hasStrip()) return "";
    const body = S.range === "day" ? V.dayStrip(S.iso) : V.weekStrips(DS.rangeDays(S.range, S.iso));
    return `<section class="card"><div class="card-head"><h2 class="card-title">${S.range === "day" ? "Day timeline" : "Day by day"}</h2><span class="grow"></span>
      <div class="seg small">${[["whole", "Whole day"], ["active", "Active hours"]].map(([v, l]) => `<button data-act="set" data-key="fit" data-val="${v}" aria-pressed="${S.fit === v}">${l}</button>`).join("")}</div>
      ${S.range === "day" ? `<button class="link-btn" data-go="timeline">Open timeline</button>` : ""}</div>${body}</section>`;
  }

  function blockHead(b, tot) {
    const lvl = V.blockLevel(b);
    const pinned = S.blockLevels[b] ? ` <span class="chip">always ${lvl}</span>` : "";
    return `<div class="card-head"><h2 class="card-title">${DS.icon(b)}${NAMES[b]}${pinned}</h2><span class="grow"></span>
      ${S.expanded[b] && !S.blockLevels[b] ? `<button class="link-btn" data-act="collapse" data-b="${b}">Less</button>` : ""}
      <button class="btn icon-btn" data-act="block-menu" data-b="${b}" aria-label="${NAMES[b]} options">${DS.icon("more", 16)}</button></div>`;
  }

  function bigLine(b, tot) {
    const used = tot.blockUsed[b];
    if (b !== "games") return `<div class="big" data-live>${DS.fmt(used, S.seconds)}</div><div class="sub">used</div>`;
    const g = tot.games.reduce((s, r) => ({ a: s.a + r.a, p: s.p + r.p, k: s.k + r.k }), { a: 0, p: 0, k: 0 });
    return `<div class="big" data-live>${DS.fmt(g.a, S.seconds)}</div><div class="sbar thin"><i class="active" data-live style="flex:${g.a}"></i><i class="passive" data-live style="flex:${g.p}"></i><i class="afk" data-live style="flex:${g.k}"></i></div>
      <div class="sub" data-live>played · open ${DS.fmt(used, S.seconds)}</div>`;
  }

  V.topRows = function (b, rows, n) {
    const now = V.nowSeg();
    const nowKey = now && DS.label(now).key;
    const max = rows[0] ? rows[0].used : 0;
    return rows
      .slice(0, n)
      .map((r) => V.row(r, { max, now: r.key === nowKey, time: b === "games" ? `${DS.fmt(r.a, S.seconds)} <small>played</small>` : null }))
      .join("");
  };

  V.block = function (b, tot) {
    const lvl = V.blockLevel(b);
    if (lvl === "detailed") return V.detailedBlock(b, tot);
    const rows = tot[b];
    const n = lvl === "intermediate" ? 5 : V.compactRows[b];
    let list = n ? `<ul class="tl">${V.topRows(b, rows, n)}</ul>` : "";
    if (n && rows.length > n) list += `<button class="link-btn tl-more" data-act="expand" data-b="${b}">+ ${rows.length - n} more ${b === "browser" ? "sites" : b}</button>`;
    if (!rows.length) list = `<p class="sub">${b === "browser" ? "No sites yet: they come from the browser extension." : "Nothing yet."}</p>`;
    const clickable = S.level === "compact" && !S.blockLevels[b] ? `data-act="expand" data-b="${b}" title="Click to show more of this block"` : "";
    return `<section class="card block ${clickable ? "clickable" : ""}" ${clickable}>${blockHead(b, tot)}${bigLine(b, tot)}${list}</section>`;
  };

  V.productivity = function (tot) {
    if (!S.catsOn) return "";
    const total = tot.levels.reduce((a, b) => a + b, 0) || 1;
    const bar = tot.levels.map((v, i) => `<i style="flex:${v};background:var(--level-${i})"></i>`).join("");
    const rows = DS.levels
      .map((n, i) => `<div><div class="lg-name"><i class="sw" style="background:var(--level-${i})"></i>${n}<small class="faint">${DS.pct(tot.levels[i], total)} %</small></div><div class="lg-val">${DS.fmt(tot.levels[i])}</div></div>`)
      .join("");
    return `<section class="card"><div class="card-head"><h2 class="card-title">${DS.icon("focus")}Productivity</h2><span class="grow"></span><span class="faint">by category and rules</span></div>
      <div class="sbar">${bar}</div><div class="legend">${rows}</div></section>`;
  };

  V.background = function (tot) {
    if (!tot.t.bgWatch && !tot.t.bgAudio) return "";
    return `<section class="card bg-card"><div><h2 class="card-title">In the background</h2><div class="sub">Not counted in used time</div></div>
      <div class="bg-vals"><div><div class="muted">${DS.icon("eye", 14)} Watching</div><b data-live>${DS.fmt(tot.t.bgWatch, S.seconds)}</b></div>
      <div><div class="muted">${DS.icon("music", 14)} Listening</div><b data-live>${DS.fmt(tot.t.bgAudio, S.seconds)}</b></div></div></section>`;
  };

  function dashboard() {
    const isos = DS.rangeDays(S.range, S.iso);
    if (DS.empty) return V.header({ levels: true }) + V.welcome();
    const tot = DS.totals(isos, S.level === "detailed" ? { state: S.filter } : null);
    if (!tot.t.used && !tot.t.w) return V.header({ levels: true }) + `<section class="card empty"><h3>No data for this ${S.range === "custom" ? "period" : S.range}</h3><p>The tracker was not running then, or it is in the future.</p><button class="btn" data-act="today">Go to today</button></section>`;
    if (S.level === "detailed") return V.header({ levels: true }) + V.detailed(tot, isos);
    const blocks = ["browser", "games", "apps"];
    const wide = blocks.filter((b) => V.blockLevel(b) === "detailed");
    const narrow = blocks.filter((b) => !wide.includes(b));
    return `${V.header({ levels: true })}${V.nowBar()}
      <div class="grid ${S.catsOn ? "g-sum" : ""}">${V.summaryCard(tot)}${V.shareCard(tot)}</div>
      ${timelineCard()}
      <div class="grid g3">${narrow.map((b) => V.block(b, tot)).join("")}</div>
      ${wide.map((b) => V.block(b, tot)).join("")}
      ${S.level === "intermediate" ? V.productivity(tot) : ""}${V.background(tot)}`;
  }

  Object.assign(V.actions, {
    expand(el, e) {
      if (e.target.closest("[data-act]") !== el) return;
      const b = el.dataset.b;
      const i = LEVELS.indexOf(V.blockLevel(b));
      if (i < 2) S.expanded[b] = LEVELS[i + 1];
      if (S.expanded[b] === "detailed" && S.detailedPin) return V.askPin("Detailed shows titles and pages.", V.render);
      V.render();
    },
    collapse(el) {
      delete S.expanded[el.dataset.b];
      V.render();
    },
    "block-menu"(el) {
      const b = el.dataset.b;
      const set = (v) => () => {
        if (v) S.blockLevels[b] = v;
        else delete S.blockLevels[b];
        delete S.expanded[b];
        V.render();
      };
      V.menu(el, [`Always show ${NAMES[b]} as`, ["Compact", set("compact"), S.blockLevels[b] === "compact"], ["Intermediate", set("intermediate"), S.blockLevels[b] === "intermediate"], ["Detailed", set("detailed"), S.blockLevels[b] === "detailed"], ["Follow the switch on top", set(null), !S.blockLevels[b]]]);
    },
  });

  V.screens.dashboard = { render: dashboard, mount: V.mountStrips, live: true };
})();
