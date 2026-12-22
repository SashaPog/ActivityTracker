/* DS.1 prototype: strips, sessions, focus, switches, heatmap, week deltas. */
(function () {
  const DS = window.DS;
  const DAY0 = () => DS.dayStartHour * 3600;
  const DAY1 = () => DAY0() + 86400;

  /* Bars for a strip: state bars, "nodata" gaps; today stops at now. */
  DS.stripBars = function (iso) {
    const day = DS.day(iso);
    const end = iso === DS.todayIso ? DS.nowSec() : iso > DS.todayIso ? DAY0() : DAY1();
    const bars = [];
    let t = DAY0();
    for (const seg of day.segs) {
      if (seg.s > t) bars.push({ s: t, e: seg.s, st: "nodata" });
      const pend = day.live && seg.e === DS.nowSec() && seg.st === "a";
      const cut = pend ? seg.e - DS.PENDING_S : seg.e;
      bars.push({ s: seg.s, e: cut, st: seg.st, seg });
      if (pend) bars.push({ s: cut, e: seg.e, st: "pending", seg });
      t = seg.e;
    }
    if (t < end) bars.push({ s: t, e: end, st: "nodata" });
    return { bars, from: DAY0(), to: DAY1() };
  };

  /* First to last tracked minute, padded 15 min, rounded out to hours. */
  DS.activeSpan = function (isos) {
    let lo = Infinity;
    let hi = -Infinity;
    for (const iso of isos)
      for (const s of DS.day(iso).segs)
        if (s.st !== "w") {
          lo = Math.min(lo, s.s);
          hi = Math.max(hi, s.e);
        }
    if (lo === Infinity) return [DAY0(), DAY1()];
    return [Math.floor((lo - 900) / 3600) * 3600, Math.ceil((hi + 900) / 3600) * 3600];
  };

  /* Game sessions: one game in front, breaks under 5 min kept. */
  DS.gameSessions = function (isos) {
    const out = [];
    for (const iso of isos) {
      let cur = null;
      for (const seg of DS.day(iso).segs) {
        const game = seg.app && DS.apps[seg.app].kind === "game";
        if (!game) continue;
        if (!cur || cur.app !== seg.app || seg.s - cur.e > 300) {
          cur = { iso, app: seg.app, s: seg.s, e: seg.e, a: 0, p: 0, k: 0 };
          out.push(cur);
        }
        cur.e = seg.e;
        cur[seg.st] += seg.e - seg.s;
      }
    }
    return out.reverse();
  };

  /* Focus sessions (§8): one category (or app) in a row for 25 min or more;
     any AFK ends one. */
  DS.focusSessions = function (iso) {
    const out = [];
    let cur = null;
    const keyOf = (seg) => (DS.view.catsOn && DS.catOf(seg).cat) || DS.label(seg).key;
    for (const seg of DS.day(iso).segs) {
      const ok = seg.st === "a" || seg.st === "p";
      const key = ok ? keyOf(seg) : null;
      if (!ok || !cur || cur.key !== key) {
        if (cur && cur.e - cur.s >= 1500) out.push(cur);
        cur = ok ? { key, s: seg.s, e: seg.e, seg } : null;
      } else cur.e = seg.e;
    }
    if (cur && cur.e - cur.s >= 1500) out.push(cur);
    return out;
  };

  /* Stretches of one kind of activity (`keyOf` names it); what is shorter than
     `min` seconds joins the stretch before it. Away stands alone. */
  DS.stretches = function (iso, min, keyOf) {
    const out = [];
    for (const seg of DS.day(iso).segs) {
      if (seg.st === "d") continue;
      const id = seg.st === "w" ? "away" : keyOf(seg);
      const last = out[out.length - 1];
      const joins = last && last.id !== "away" && id !== "away" && (last.id === id || seg.e - seg.s < min);
      if (joins) Object.assign(last, { e: seg.e, segs: last.segs.concat(seg) });
      else out.push({ id, s: seg.s, e: seg.e, segs: [seg] });
    }
    return out;
  };

  /* What was in front during some segments: name and time, most first. */
  DS.namesIn = function (segs) {
    const m = new Map();
    segs.forEach((s) => m.set(DS.label(s).name, (m.get(DS.label(s).name) || 0) + s.e - s.s));
    return [...m.entries()].map(([name, used]) => ({ name, used })).sort((a, b) => b.used - a.used);
  };

  /* Context switches per hour: changes of what is in front. */
  DS.switchesPerHour = function (iso) {
    const hours = new Array(24).fill(0);
    let last = null;
    for (const seg of DS.day(iso).segs) {
      if (!DS.isUsed(seg)) continue;
      const key = DS.label(seg).key;
      if (last && key !== last) hours[Math.floor(seg.s / 3600) % 24]++;
      last = key;
    }
    return hours;
  };

  /* Hour × weekday heatmap of used minutes for a week. */
  DS.heatmap = function (isos) {
    return isos.map((iso) => {
      const hours = new Array(24).fill(0);
      for (const seg of DS.day(iso).segs) {
        if (!DS.isUsed(seg)) continue;
        for (let t = seg.s; t < seg.e; t += 60) hours[Math.floor(t / 3600) % 24] += 60;
      }
      return hours;
    });
  };

  /* Average used seconds per weekday and hour over a period (§8). Days the
     tracker did not run do not count. Rows: Mon … Sun. */
  DS.heatmapAverage = function (isos) {
    const tracked = isos.filter((iso) => DS.day(iso).segs.length);
    const sum = DS.DAYS.map(() => ({ days: 0, hours: new Array(24).fill(0) }));
    DS.heatmap(tracked).forEach((hours, i) => {
      const row = sum[DS.weekday(tracked[i])];
      row.days++;
      hours.forEach((s, h) => (row.hours[h] += s));
    });
    return sum.map((r) => ({ days: r.days, hours: r.hours.map((s) => (r.days ? s / r.days : 0)) }));
  };

  /* The weekly report of the week starting on monday (§9.4). */
  DS.weekReport = function (monday) {
    const days = DS.rangeDays("week", monday);
    const prev = DS.rangeDays("week", DS.addDays(monday, -7));
    const cur = DS.totals(days);
    const old = DS.totals(prev);
    const perDay = days.map((iso) => ({ iso, used: DS.totals([iso]).t.used }));
    const best = perDay.reduce((a, b) => (b.used > a.used ? b : a), perDay[0]);
    const focus = days.flatMap((iso) => DS.focusSessions(iso).map((f) => ({ ...f, iso })));
    const longest = focus.reduce((a, b) => (!a || b.e - b.s > a.e - a.s ? b : a), null);
    return { days, cur, old, perDay, best, longest };
  };
})();
