/* Version 2 "Ledger": the rail, the column on the left that every screen with
   time is read from: the hours of a day, the days of a period, the weeks. */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;
  V.railRoom = 600; /* px, measured in scroll.js */
  const NOTE = 46; /* the least height of a note, so two never overlap */
  const clamp = (lo, v, hi) => Math.max(lo, Math.min(v, hi));

  /* Stretches of the day: by category, or by app while categories are off. */
  V.railStretches = (iso) => DS.stretches(iso, 1800, (seg) => (S.catsOn ? DS.catOf(seg).cat || "none" : DS.label(seg).key)).filter((r) => r.id !== "away");
  /* The two main names, or one when two do not fit the rail. */
  function noteName(r) {
    const two = V.namesOf(r, 2);
    return two.length > 25 ? V.namesOf(r, 1) : two;
  }
  V.namesOf = (r, n) => DS.namesIn(r.segs.filter(DS.isUsed)).slice(0, n).map((x) => x.name).join(", ");

  /* Notes start beside their stretch and move down (or up at the end) when
     there is no room. */
  function noteTops(runs, y, height) {
    const tops = [];
    runs.forEach((r, i) => tops.push(Math.max(y(r.s), i ? tops[i - 1] + NOTE : 0)));
    let limit = height - NOTE + 8;
    for (let i = tops.length - 1; i >= 0; i--) {
      tops[i] = Math.min(tops[i], limit);
      limit = tops[i] - NOTE;
    }
    return tops;
  }

  function dayRail(iso) {
    const day = DS.day(iso);
    const [from, to] = DS.activeSpan([iso]);
    const runs = V.railStretches(iso);
    const height = Math.max(clamp(360, V.railRoom, 900), runs.length * NOTE + 10);
    const y = (t) => ((t - from) / (to - from)) * height;
    const box = (s, e) => `top:${y(s).toFixed(1)}px;height:${Math.max(1, y(e) - y(s)).toFixed(1)}px`;
    const hours = [];
    for (let t = from; t <= to; t += to - from > 12 * 3600 ? 7200 : 3600) hours.push(`<span style="top:${y(t)}px">${DS.hhmm(t)}</span>`);
    const bars = day.segs.filter((s) => s.st !== "w").map((s) => `<i class="${V.STATE[s.st] || "desktop"}" style="${box(s.s, s.e)}"></i>`).join("");
    const bg = day.bg.map((b) => `<i style="${box(b.s, b.e)}" title="${b.kind === "watch" ? "Watching" : "Listening"} in the background: ${DS.esc(b.site)}"></i>`).join("");
    const tops = noteTops(runs, y, height);
    const lines = runs
      .map((r, i) => {
        const [a, b, mid] = [y(r.s) + 2, y(r.e) - 2, tops[i] + 22];
        return `<path d="M1 ${a.toFixed(1)}V${b.toFixed(1)}M1 ${clamp(a, mid, b).toFixed(1)}L18 ${mid.toFixed(1)}"/>`;
      })
      .join("");
    const notes = runs
      .map((r, i) => `<button class="rail-note" style="top:${tops[i]}px" title="${DS.hhmm(r.s)} to ${DS.hhmm(r.e)}" data-act="stretch" data-i="${iso} ${i}" aria-pressed="${S.stretch === `${iso} ${i}`}"><b>${DS.esc(noteName(r))}</b><span>${DS.fmt(r.e - r.s)}</span></button>`)
      .join("");
    const now = iso === DS.todayIso ? `<div class="rail-now" style="top:${y(DS.nowSec())}px"></div>` : "";
    return `<aside class="card rail-box"><div class="card-head"><h2 class="card-title">Your day</h2><span class="grow"></span><button class="link-btn" data-act="guide" data-on="1">How to read this</button></div><div class="rail" style="height:${height}px"><div class="rail-hours">${hours.join("")}</div><div class="rail-col">${bars}${now}</div><div class="rail-bg">${bg}</div><svg class="rail-lines" aria-hidden="true">${lines}</svg><div class="rail-notes">${notes}</div></div></aside>`;
  }

  function daysRail(isos) {
    const days = isos.filter((iso) => iso <= DS.todayIso).map((iso) => ({ iso, t: DS.totals([iso]).t }));
    const max = Math.max(1, ...days.map((d) => d.t.used));
    const row = ({ iso, t }) => `<button data-act="open-day" data-iso="${iso}" ${t.used ? "" : "disabled"}><b>${DS.DAYS[DS.weekday(iso)]} <span>${DS.shortDate(iso)}</span></b><span>${t.used ? DS.fmt(t.used) : "no data"}</span><i class="sbar thin" style="width:${(t.used / max) * 100}%"><i class="active" style="flex:${t.a + t.pending}"></i><i class="passive" style="flex:${t.p}"></i><i class="afk" style="flex:${t.k}"></i></i></button>`;
    return `<aside class="card rail-list"><h2 class="card-title">Days</h2>${days.map(row).join("")}</aside>`;
  }

  V.rail = (isos) => (isos.length === 1 ? dayRail(isos[0]) : daysRail(isos));

  /* The weeks that have a report. */
  V.weeksRail = function () {
    const weeks = [];
    for (let w = DS.addDays(DS.monday(DS.todayIso), -7); w >= DS.monday(DS.FIRST_DAY); w = DS.addDays(w, -7)) weeks.push(w);
    const row = (w) => `<button data-act="open-week" data-iso="${w}" aria-pressed="${S.repWeek === w}"><b>${DS.shortDate(w)} to ${DS.shortDate(DS.addDays(w, 6))}</b><span>${DS.fmt(DS.totals(DS.rangeDays("week", w)).t.used)}</span></button>`;
    return `<aside class="card rail-list"><h2 class="card-title">Weeks</h2>${weeks.map(row).join("")}</aside>`;
  };

  /* What one stretch of the day held. */
  V.stretchCard = function (iso) {
    const r = S.stretch && S.stretch.startsWith(iso) && V.railStretches(iso)[S.stretch.split(" ")[1]];
    if (!r) return "";
    const items = DS.namesIn(r.segs.filter(DS.isUsed));
    const rows = items.map((x) => `<li class="tl-row"><span class="name">${DS.esc(x.name)}</span><span class="time">${DS.fmt(x.used)}</span><span class="bar"><i style="width:${(x.used / items[0].used) * 100}%"></i></span></li>`).join("");
    return `<section class="card stretch"><div class="card-head"><h2 class="card-title">${DS.hhmm(r.s)} to ${DS.hhmm(r.e)}</h2><span class="muted">${DS.fmt(r.e - r.s)}</span><span class="grow"></span><button class="btn" data-go="timeline">Open in the timeline</button><button class="btn icon-btn" data-act="stretch" data-i="${S.stretch}" aria-label="Close">${DS.icon("x", 16)}</button></div><ul class="tl kids-only">${rows}</ul></section>`;
  };

  Object.assign(V.actions, {
    stretch(el) {
      S.stretch = el.dataset.i === S.stretch ? null : el.dataset.i;
      V.render();
      if (S.stretch) V.toTop();
    },
    "open-day"(el) {
      Object.assign(S, { range: "day", iso: el.dataset.iso });
      V.render();
    },
    "open-week"(el) {
      S.repWeek = el.dataset.iso;
      V.render();
    },
  });
})();
