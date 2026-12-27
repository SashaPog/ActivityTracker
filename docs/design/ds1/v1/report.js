/* Version 1 "Classic": the weekly report (§9.4, 7.7), short and detailed. */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;
  const LAST = () => DS.addDays(DS.monday(DS.todayIso), -7);
  S.repWeek = S.repWeek && S.repWeek <= LAST() ? S.repWeek : LAST();
  S.repMode = S.repMode || "short";

  function delta(cur, old, opts) {
    if (!old) return `<span class="delta flat">new</span>`;
    const d = cur - old;
    const p = Math.round((d / old) * 100);
    const good = opts && opts.lowerIsBetter ? d < 0 : d > 0;
    const cls = Math.abs(p) < 3 ? "flat" : good ? "up" : "down";
    return `<span class="delta ${cls}">${d >= 0 ? "▲" : "▼"} ${DS.fmt(Math.abs(d))} <small>${p >= 0 ? "+" : ""}${p} %</small></span>`;
  }

  function dayBars(rep) {
    const max = Math.max(...rep.perDay.map((d) => d.used), 1);
    return `<div class="daybars">${rep.perDay
      .map((d) => `<div class="db ${d.iso === rep.best.iso ? "best" : ""}"><span class="db-v">${DS.fmt(d.used).replace(/ \d+\u00a0min$/, "")}</span><i style="--h:${d.used / max}"></i><span class="db-d">${DS.DAYS[DS.weekday(d.iso)]}</span></div>`)
      .join("")}</div>`;
  }

  function stateRow(rep) {
    const c = rep.cur.t;
    const o = rep.old.t;
    return [["a", "Active", "active"], ["p", "Passive", "passive"], ["k", "AFK", "afk"]]
      .map(([k, n, cls]) => `<div class="kv"><div class="lg-name"><i class="sw ${cls}"></i>${n}</div><b>${DS.fmt(c[k] + (k === "a" ? c.pending : 0))}</b>${delta(c[k], o[k], { lowerIsBetter: k === "k" })}</div>`)
      .join("");
  }

  function catRows(rep, n) {
    const cur = DS.catShare(rep.cur);
    const old = new Map(DS.catShare(rep.old).map((c) => [c.id, c.used]));
    return cur
      .slice(0, n)
      .map((c) => `<li class="rep-row"><i class="sw" style="background:var(${c.color})"></i><span class="grow">${DS.esc(c.name)}</span><b>${DS.fmt(c.used)}</b>${delta(c.used, old.get(c.id))}</li>`)
      .join("");
  }

  function levelRows(rep) {
    return DS.levels
      .map((n, i) => `<li class="rep-row"><i class="sw" style="background:var(--level-${i})"></i><span class="grow">${n}</span><b>${DS.fmt(rep.cur.levels[i])}</b>${delta(rep.cur.levels[i], rep.old.levels[i], { lowerIsBetter: i === 4 })}</li>`)
      .join("");
  }

  function short(rep) {
    const f = rep.longest;
    const fName = f ? (S.catsOn && DS.cat(f.key) ? DS.cat(f.key).name : DS.label(f.seg).name) : "—";
    const cats = S.catsOn
      ? `<div class="grid g2"><section class="card"><h2 class="card-title">Top categories</h2><ul class="rep-list">${catRows(rep, 3)}</ul></section>
         <section class="card"><h2 class="card-title">Productivity</h2><ul class="rep-list">${levelRows(rep)}</ul></section></div>`
      : "";
    return `<section class="card rep-hero"><div><div class="muted">Used this week</div><div class="big summary">${DS.fmt(rep.cur.t.used)}</div>${delta(rep.cur.t.used, rep.old.t.used)} <span class="faint">vs the week before</span>
      <div class="rep-states">${stateRow(rep)}</div></div>${dayBars(rep)}</section>${cats}
      <div class="grid g2"><section class="card hl"><span class="hl-ico">${DS.icon("focus", 22)}</span><div><div class="muted">Longest focus session</div><b class="hl-v">${f ? DS.fmt(f.e - f.s) : "—"}</b><div class="sub">${f ? `${DS.esc(fName)} · ${DS.DAYS[DS.weekday(f.iso)]} ${DS.hhmm(f.s)}–${DS.hhmm(f.e)}` : ""}</div></div></section>
      <section class="card hl"><span class="hl-ico">${DS.icon("flame", 22)}</span><div><div class="muted">Most-used day</div><b class="hl-v">${DS.longDate(rep.best.iso).replace(/, \d{4}$/, "")}</b><div class="sub">${DS.fmt(rep.best.used)} used</div></div></section></div>`;
  }

  function blockTop(rep, b, name) {
    const old = new Map(rep.old[b].map((r) => [r.key, b === "games" ? r.a : r.used]));
    const rows = rep.cur[b].slice(0, 10);
    const max = rows[0] ? (b === "games" ? rows[0].a : rows[0].used) : 0;
    const list = rows.map((r) => {
      const v = b === "games" ? r.a : r.used;
      return `<li class="tl-row rep-tl">${V.tile(r)}<span class="name">${DS.esc(r.name)}</span><span class="time">${DS.fmt(v)}${b === "games" ? " played" : ""} ${delta(v, old.get(r.key))}</span><span class="bar"><i style="width:${(v / max) * 100}%"></i></span></li>`;
    }).join("");
    return `<section class="card"><h2 class="card-title">${DS.icon(b)}${name} <span class="faint">top 10</span></h2><ul class="tl">${list || '<li class="muted">Nothing this week.</li>'}</ul></section>`;
  }

  function detailed(rep) {
    const byGame = new Map();
    for (const g of DS.gameSessions(rep.days)) byGame.set(g.app, [...(byGame.get(g.app) || []), g]);
    const sessions = [...byGame].map(([app, list]) => {
      const rows = [...list].sort((a, b) => b.e - b.s - (a.e - a.s)).slice(0, 3)
        .map((g) => `<li class="rep-row"><span class="grow">${DS.DAYS[DS.weekday(g.iso)]} ${DS.hhmm(g.s)}–${DS.hhmm(g.e)} <span class="faint">played ${DS.fmt(g.a)} · AFK ${DS.fmt(g.k)}</span></span><b>${DS.fmt(g.e - g.s)}</b></li>`).join("");
      return `<div class="card"><h3>${DS.esc(DS.apps[app].name)} <span class="faint">${list.length} session${list.length === 1 ? "" : "s"}</span></h3><ul class="rep-list">${rows}</ul><button class="btn ghost">All ${list.length} session${list.length === 1 ? "" : "s"}</button></div>`;
    }).join("");
    const sw = rep.days.map((iso) => DS.switchesPerHour(iso).reduce((a, b) => a + b, 0));
    const swMax = Math.max(...sw, 1);
    const perDayLevels = rep.days.map((iso) => DS.totals([iso]).levels);
    const lvMax = Math.max(...perDayLevels.map((l) => l.reduce((a, b) => a + b, 0)), 1);
    const cats = S.catsOn
      ? `<div class="grid g2"><section class="card"><h2 class="card-title">All categories</h2><ul class="rep-list">${catRows(rep, 20)}</ul></section>
         <section class="card"><h2 class="card-title">Productivity per day</h2><div class="stackbars">${perDayLevels.map((l, d) => `<div class="sb"><div class="sb-col" style="--h:${l.reduce((a, b) => a + b, 0) / lvMax}">${l.map((v, i) => `<i style="flex:${v};background:var(--level-${i})"></i>`).reverse().join("")}</div><span>${DS.DAYS[d]}</span></div>`).join("")}</div>
         <div class="legend inline">${DS.levels.map((n, i) => `<span class="lg-name"><i class="sw" style="background:var(--level-${i})"></i>${n}</span>`).join("")}</div></section></div>`
      : "";
    return `${short(rep)}<div class="grid g3">${blockTop(rep, "browser", "Browser")}${blockTop(rep, "apps", "Apps")}${blockTop(rep, "games", "Games")}</div>
      <section class="card"><h2 class="card-title">${DS.icon("games")}Game sessions <span class="faint">longest first</span></h2>${sessions ? `<div class="grid g3">${sessions}</div>` : '<p class="muted">No games this week.</p>'}</section>
      ${cats}<div class="grid g2"><section class="card"><h2 class="card-title">${DS.icon("calendar")}Hours of the week</h2>${V.heatmap(rep.days)}</section>
      <section class="card"><h2 class="card-title">${DS.icon("swap")}Context switches per day</h2><div class="daybars small">${sw.map((n, d) => `<div class="db"><span class="db-v">${n}</span><i style="--h:${n / swMax}"></i><span class="db-d">${DS.DAYS[d]}</span></div>`).join("")}</div></section></div>`;
  }

  function render() {
    const days = DS.rangeDays("week", S.repWeek);
    const label = `${DS.shortDate(days[0])} – ${DS.shortDate(days[6])}, ${days[6].slice(0, 4)}`;
    const head = `<header class="topbar"><div><h1 class="title">Weekly report</h1><div class="subtitle">${label} · Monday ${DS.hhmm(DS.dayStartHour * 3600)} to Monday ${DS.hhmm(DS.dayStartHour * 3600)}</div></div>
      <div class="controls"><button class="btn icon-btn" data-act="rep-step" data-d="-7" aria-label="Older week" ${S.repWeek <= DS.FIRST_DAY ? "disabled" : ""}>${DS.icon("prev", 16)}</button>
      <button class="btn icon-btn" data-act="rep-step" data-d="7" aria-label="Newer week" ${S.repWeek >= LAST() ? "disabled" : ""}>${DS.icon("next", 16)}</button>
      <div class="seg">${[["short", "Short"], ["detailed", "Detailed"]].map(([v, l]) => `<button data-act="rep-mode" data-v="${v}" aria-pressed="${S.repMode === v}">${l}</button>`).join("")}</div></div></header>`;
    if (DS.empty) return head + `<section class="card empty"><h3>The first report comes after the first full week</h3><p>Every Monday a short summary of the week before shows here, with a notification you can switch off in Settings.</p></section>`;
    const rep = DS.weekReport(S.repWeek);
    const note = S.repWeek === LAST() ? `<p class="note">${DS.icon("info", 16)}<span>New: this report was announced by a tray notification on Monday. Turn it off in Settings → General.</span></p>` : "";
    return head + note + (S.repMode === "detailed" ? detailed(rep) : short(rep));
  }

  Object.assign(V.actions, {
    "rep-step"(el) {
      S.repWeek = DS.addDays(S.repWeek, Number(el.dataset.d));
      V.render();
    },
    "rep-mode"(el) {
      S.repMode = el.dataset.v;
      V.render();
    },
  });

  V.screens.reports = { render };
})();
