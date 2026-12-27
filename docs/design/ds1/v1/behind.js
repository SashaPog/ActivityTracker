/* What played in the background, in Detailed
   only; the other levels show the totals. A day lists it in the
   order it played; a longer range lists the sources, the longest first. */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;
  const SHOWN = 6;
  const KIND = (V.BEHIND = { watch: ["eye", "On screen"], audio: ["music", "Sound only"] });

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
      return row(b, `${DS.hhmm(b.s)} – ${live ? "now" : DS.hhmm(b.e)}`, b.title, live);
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

  function totals(tot) {
    if (!tot.t.bgWatch && !tot.t.bgAudio) return "";
    return `<section class="card bg-card"><div><h2 class="card-title">In the background</h2><div class="sub">Not counted in used time</div></div>
      <div class="bg-vals"><div><div class="muted">${DS.icon("eye", 14)} On screen</div><b data-live>${DS.fmt(tot.t.bgWatch, S.seconds)}</b></div>
      <div><div class="muted">${DS.icon("music", 14)} Sound only</div><b data-live>${DS.fmt(tot.t.bgAudio, S.seconds)}</b></div></div></section>`;
  }

  V.background = function (tot) {
    const card = totals(tot);
    if (!card || S.level !== "detailed") return card;
    const day = S.range === "day";
    const rows = day ? dayRows(S.iso) : rangeRows(DS.rangeDays(S.range, S.iso));
    const rest = rows.length - SHOWN;
    const ol = (items) => `<ol class="bh ${day ? "" : "bh-range"}">${items.join("")}</ol>`;
    const more = rest > 0 ? `<button class="link-btn" data-act="behind-all">+ ${rest} more</button>` : "";
    V.actions["behind-all"] = () => V.longList("In the background", ol(rows));
    const list = ol(rows.slice(0, SHOWN)) + more;
    return card.replace("</section>", `${list}</section>`);
  };
})();
