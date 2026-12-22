/* Version 1 "Classic": the header (range picker, date, level switch) and the
   top-list row, used by several screens. */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;

  const containsToday = () => DS.rangeDays(S.range, S.iso).includes(DS.todayIso);
  V.isTodayView = () => S.range === "day" && S.iso === DS.todayIso;

  function title() {
    const days = DS.rangeDays(S.range, S.iso);
    if (S.range === "day") return S.iso === DS.todayIso ? "Today" : S.iso === DS.addDays(DS.todayIso, -1) ? "Yesterday" : DS.longDate(S.iso).replace(/, \d{4}$/, "");
    if (S.range === "week") return containsToday() ? "This week" : `${DS.shortDate(days[0])} – ${DS.shortDate(days[6])}`;
    if (S.range === "custom") return `${DS.shortDate(days[0])} – ${DS.shortDate(days[days.length - 1])}`;
    return containsToday() ? "This month" : `${DS.MONTHS[DS.date(S.iso).getUTCMonth()]} ${S.iso.slice(0, 4)}`;
  }
  function dateLine() {
    const days = DS.rangeDays(S.range, S.iso);
    if (S.range === "day") return DS.longDate(S.iso);
    if (S.range === "week") return `${DS.longDate(days[0]).replace(/, \d{4}$/, "")} – ${DS.longDate(days[6])}`;
    const count = S.range === "custom" ? ` · ${days.length} ${days.length === 1 ? "day" : "days"}` : "";
    return `${DS.shortDate(days[0])} – ${DS.shortDate(days[days.length - 1])}, ${days[0].slice(0, 4)}${count}`;
  }

  /* Wide windows (wide.css) show what happens now in the header, others in a band. */
  V.wide = matchMedia("(min-width: 1600px)");
  V.wide.addEventListener("change", () => V.render());
  V.nowBand = () => (V.wide.matches ? "" : V.nowBar());

  V.header = function (opts) {
    const seg = (key, vals) =>
      `<div class="seg" role="group">${vals.map(([v, l]) => `<button data-act="set" data-key="${key}" data-val="${v}" aria-pressed="${S[key] === v}">${l}</button>`).join("")}</div>`;
    const ranges = seg("range", [["day", "Day"], ["week", "Week"], ["month", "Month"]]).replace("</div>", `<button data-act="custom" aria-pressed="${S.range === "custom"}" title="Pick the first and the last day">Custom</button></div>`);
    const levels = opts.levels ? seg("level", [["compact", "Compact"], ["intermediate", "Intermediate"], ["detailed", "Detailed"]]) : "";
    const note = DS.dayStartHour ? `<span>· day starts at ${DS.hhmm(DS.dayStartHour * 3600)}</span>` : "";
    return `<header class="topbar"><div><h1 class="title">${opts.title || title()}</h1>
      <div class="subtitle"><button class="date-btn" data-act="cal" title="Pick a day, week or month">${DS.icon("calendar", 14)}${dateLine()}</button>${note}</div></div>
      <div class="controls period">${opts.ranges === false ? "" : ranges}
      <button class="btn icon-btn" data-act="step" data-d="-1" aria-label="Earlier">${DS.icon("prev", 16)}</button>
      <button class="btn icon-btn" data-act="step" data-d="1" aria-label="Later" ${containsToday() ? "disabled" : ""}>${DS.icon("next", 16)}</button>
      <button class="btn" data-act="today" ${containsToday() ? "disabled" : ""}>Today</button></div>${opts.now && V.wide.matches ? V.nowBar() : ""}${levels && `<div class="controls">${levels}</div>`}</header>`;
  };

  /* Moves the custom period by its own length; it never ends after today. */
  function shiftCustom(n) {
    const { from, to } = DS.custom;
    const len = DS.daysBetween(from, to).length;
    const end = n === Infinity || DS.addDays(to, n) > DS.todayIso ? DS.todayIso : DS.addDays(to, n);
    V.setCustom(DS.addDays(end, 1 - len), end);
  }
  V.setCustom = function (from, to) {
    Object.assign(S, { range: "custom", custom: { from, to }, iso: to });
    V.render();
  };

  Object.assign(V.actions, {
    set(el) {
      const v = el.dataset.val;
      if (el.dataset.key === "level" && v === "detailed" && S.detailedPin) return V.askPin("Detailed mode shows window titles and pages.", () => ((S.level = v), V.render()));
      S[el.dataset.key] = v === "null" ? null : v;
      V.render();
    },
    step(el) {
      const d = Number(el.dataset.d);
      if (S.range === "day") S.iso = DS.addDays(S.iso, d);
      else if (S.range === "week") S.iso = DS.addDays(S.iso, d * 7);
      else if (S.range === "custom") return shiftCustom(d * DS.daysBetween(DS.custom.from, DS.custom.to).length);
      else {
        const x = DS.date(S.iso.slice(0, 8) + "01");
        x.setUTCMonth(x.getUTCMonth() + d);
        S.iso = DS.iso(x);
      }
      if (S.iso > DS.todayIso) S.iso = DS.todayIso;
      V.render();
    },
    today() {
      S.iso = DS.todayIso;
      if (S.range === "custom") return shiftCustom(Infinity);
      V.render();
    },
    cal(el) {
      V.datePicker(el, S.range === "custom");
    },
    custom(el) {
      V.datePicker(el, true);
    },
  });

  /* ---- the live identity: what is in front now ---- */
  V.nowSeg = function () {
    if (!V.isTodayView() || DS.empty || S.pause) return null;
    const segs = DS.day(DS.todayIso).segs;
    return segs[segs.length - 1];
  };

  /* A tile: site initial on its color, a lock for private, grey for apps. */
  V.tile = function (r) {
    if (r.kind === "private") return `<span class="tile grey">${DS.icon("privacy")}</span>`;
    if (r.kind === "site") return `<span class="tile" style="background:${DS.siteColor(r.name)}">${DS.esc(r.name[0].toUpperCase())}</span>`;
    if (r.kind === "alias") return `<span class="tile grey" style="color:var(--link)">${DS.esc(r.name[0])}</span>`;
    return `<span class="tile grey">${DS.esc(r.name[0])}</span>`;
  };

  /* One row of a top list. o: {max, now, chev, open, key, time, live, noTile} */
  V.row = function (r, o) {
    const pct = o.max ? Math.max(1.5, (r.used / o.max) * 100) : 0;
    const chev = o.chev === undefined ? "" : o.chev ? `<button class="chev ${o.open ? "open" : ""}" data-act="toggle" data-key="${DS.esc(o.key)}" aria-expanded="${!!o.open}" aria-label="Show what is inside ${DS.esc(r.name)}">${DS.icon("chevron", 14)}</button>` : `<span class="chev-space"></span>`;
    const pill = o.now ? `<span class="now-pill">NOW</span>` : "";
    const time = o.time || DS.fmt(r.used, S.seconds);
    return `<li class="tl-row ${o.chev !== undefined ? "has-chev" : ""} ${o.now ? "now" : ""}">${chev}${o.noTile ? "" : V.tile(r)}
      <span class="name" title="${DS.esc(r.name)}">${r.name === "No title" ? "<em>No title</em>" : DS.esc(r.name)}${pill}</span>
      <span class="time" ${o.now ? "data-live" : ""}>${time}</span>
      <span class="bar"><i ${o.now ? "data-live" : ""} style="width:${pct.toFixed(2)}%"></i></span></li>`;
  };
  V.actions.toggle = (el) => {
    S.open[el.dataset.key] = !S.open[el.dataset.key];
    V.render();
  };
})();
