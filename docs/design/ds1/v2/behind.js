/* Version 2 "Ledger": what played in the background. A day lists it in the
   order it played; a longer range lists the sources, the longest first. */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;
  const SHOWN = 6;
  const KIND = (V.BEHIND = { watch: ["eye", "Watching"], audio: ["music", "Listening"] });

  /* Titles wait for the PIN where Detailed does. */
  const titleOf = (b) => (S.detailedPin && S.level !== "detailed" ? "" : b.title);
  const tile = (b) => V.tile({ kind: b.site.includes(".") ? "site" : "app", name: b.site });

  function row(b, when, more, live) {
    const [icon, word] = KIND[b.kind];
    const pill = live ? `<span class="now-pill">NOW</span>` : "";
    return `<li class="bh-row"><span class="bh-when">${when}</span>${tile(b)}<span class="bh-what"><b>${DS.esc(b.site)}${pill}</b><span title="${DS.esc(more)}">${DS.esc(more)}</span></span>
      <span class="bh-kind" title="${word}">${DS.icon(icon, 14)}<span>${word}</span></span><strong ${live ? "data-live" : ""}>${DS.fmt(b.e - b.s, S.seconds)}</strong></li>`;
  }

  function dayRows(iso) {
    const list = [...DS.day(iso).bg].sort((a, b) => a.s - b.s);
    return list.map((b) => {
      const live = iso === DS.todayIso && b.e >= DS.nowSec();
      return row(b, `${DS.hhmm(b.s)} – ${live ? "now" : DS.hhmm(b.e)}`, titleOf(b), live);
    });
  }

  /* One entry per source and kind: its time, and on how many days it played. */
  function sources(isos) {
    const all = new Map();
    for (const iso of isos)
      for (const b of DS.day(iso).bg) {
        const key = b.kind + b.site;
        const sum = all.get(key) || { ...b, s: 0, e: 0, days: new Set() };
        sum.e += b.e - b.s;
        sum.days.add(iso);
        all.set(key, sum);
      }
    return [...all.values()].sort((a, b) => b.e - a.e);
  }
  const rangeRows = (isos) => sources(isos).map((b) => row(b, "", `on ${b.days.size} ${b.days.size === 1 ? "day" : "days"}`, false));

  const totals = V.background;
  V.background = function (tot) {
    const card = totals(tot);
    if (!card) return "";
    const day = S.range === "day";
    const rows = day ? dayRows(S.iso) : rangeRows(DS.rangeDays(S.range, S.iso));
    const rest = rows.length - SHOWN;
    const toggle = rest > 0 ? `<button class="link-btn" data-act="toggle" data-key="behind" aria-expanded="${!!S.open.behind}">${S.open.behind ? "Show fewer" : `+ ${rest} more`}</button>` : "";
    const list = `<ol class="bh ${day ? "" : "bh-range"}">${(S.open.behind ? rows : rows.slice(0, SHOWN)).join("")}</ol>${toggle}`;
    return card.replace("</section>", `${list}</section>`);
  };
})();
