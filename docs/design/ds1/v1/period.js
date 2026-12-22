/* Version 1 "Classic": the date picker (P.5). One click picks a day, a week or
   a month; in "Custom" two clicks pick the first and the last day. */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;

  function weekNo(iso) {
    const thu = new Date(DS.date(iso).getTime() + (3 - DS.weekday(iso)) * 86400000);
    const jan1 = new Date(Date.UTC(thu.getUTCFullYear(), 0, 1));
    return Math.ceil(((thu - jan1) / 86400000 + 1) / 7);
  }
  function addMonths(month, n) {
    const d = DS.date(month + "-01");
    d.setUTCMonth(d.getUTCMonth() + n);
    return DS.iso(d).slice(0, 7);
  }

  /* p: {month, custom, from, to}; `to` is null while the end is being picked. */
  function dayButton(d, p) {
    const inside = p.custom && p.to && d >= p.from && d <= p.to;
    const marked = p.custom ? d === p.from || d === p.to : S.range === "day" && d === S.iso;
    const cls = [
      d.slice(0, 7) !== p.month ? "out" : "",
      !DS.hasData(d) || DS.empty ? "nodata" : "",
      d === DS.todayIso ? "today" : "",
      inside ? "in" : "",
      marked ? "sel" : "",
    ];
    return `<button class="cal-d ${cls.join(" ")}" data-day="${d}" aria-label="${DS.longDate(d)}" aria-pressed="${marked}" ${d > DS.todayIso ? "disabled" : ""}>${Number(d.slice(8))}</button>`;
  }

  function weekRow(mon, p) {
    const no = p.custom
      ? `<span class="cal-wk">W${weekNo(mon)}</span>`
      : `<button class="cal-wk" data-week="${mon}" title="Pick this week" ${mon > DS.todayIso ? "disabled" : ""}>W${weekNo(mon)}</button>`;
    return no + DS.rangeDays("week", mon).map((d) => dayButton(d, p)).join("");
  }

  function grid(p) {
    const start = DS.monday(p.month + "-01");
    const weeks = [0, 1, 2, 3, 4, 5].map((w) => DS.addDays(start, w * 7)).filter((mon, w) => w < 4 || mon.slice(0, 7) === p.month);
    return `<div class="cal-grid"><span></span>${DS.DAYS.map((d) => `<span class="cal-dow">${d.slice(0, 2)}</span>`).join("")}${weeks.map((mon) => weekRow(mon, p)).join("")}</div>`;
  }

  function head(p) {
    const name = `${DS.MONTHS[Number(p.month.slice(5)) - 1]} ${p.month.slice(0, 4)}`;
    const title = p.custom ? `<span class="cal-title">${name}</span>` : `<button class="link-btn cal-title" data-month title="Pick this month">${name}</button>`;
    const last = p.month >= DS.todayIso.slice(0, 7) ? "disabled" : "";
    return `<div class="cal-head"><button class="btn icon-btn" data-turn="-1" aria-label="Previous month">${DS.icon("prev", 16)}</button>${title}
      <button class="btn icon-btn" data-turn="1" aria-label="Next month" ${last}>${DS.icon("next", 16)}</button></div>`;
  }

  function customParts(p) {
    const box = (label, iso, on) => `<div class="cal-end ${on ? "on" : ""}"><span class="faint">${label}</span><b>${iso ? DS.shortDate(iso) : "click a day"}</b></div>`;
    const quick = [7, 14, 30].map((n) => `<button class="btn" data-last="${n}">Last ${n} days</button>`).join("");
    return { top: `<div class="cal-ends" aria-live="polite">${box("First day", p.from, !!p.to)}<span>→</span>${box("Last day", p.to, !p.to)}</div>`, bottom: `<div class="cal-quick">${quick}</div>` };
  }

  function html(p) {
    if (!p.custom) return `${head(p)}${grid(p)}<p class="faint cal-foot">Dimmed days have no data. A week number or the month's name picks it whole.</p>`;
    const c = customParts(p);
    return `${c.top}${head(p)}${grid(p)}${c.bottom}`;
  }

  /* Shades the days between the first day and the pointer. */
  function preview(pop, p, to) {
    const [a, b] = [p.from, to].sort();
    pop.querySelectorAll("[data-day]").forEach((el) => el.classList.toggle("in", el.dataset.day >= a && el.dataset.day <= b));
  }

  V.datePicker = function (anchor, custom) {
    const p = { custom, month: S.iso.slice(0, 7), from: DS.custom.from, to: DS.custom.to };
    const pop = document.body.appendChild(Object.assign(document.createElement("div"), { className: "pop cal" }));
    const draw = () => (pop.innerHTML = html(p));
    draw();
    const r = anchor.getBoundingClientRect();
    pop.style.left = Math.max(8, Math.min(r.left, innerWidth - pop.offsetWidth - 8)) + "px";
    pop.style.top = r.bottom + 6 + "px";
    const close = DS.onOutside(pop, () => pop.remove());
    const pick = (range, iso) => (close(), Object.assign(S, { range, iso }), V.render());
    const pickCustom = (from, to) => (close(), V.setCustom(from, to));

    function pickDay(d) {
      if (!custom) return pick("day", d);
      if (!p.to) return pickCustom(...[p.from, d].sort());
      Object.assign(p, { from: d, to: null });
      draw();
      pop.querySelector(`[data-day="${d}"]`).focus();
    }
    pop.addEventListener("click", (e) => {
      const b = e.target.closest("button");
      if (!b) return;
      if (b.dataset.turn) return (p.month = addMonths(p.month, Number(b.dataset.turn))), draw();
      if (b.dataset.day) return pickDay(b.dataset.day);
      if (b.dataset.week) return pick("week", b.dataset.week);
      if (b.dataset.last) return pickCustom(DS.addDays(DS.todayIso, 1 - Number(b.dataset.last)), DS.todayIso);
      pick("month", p.month + "-01");
    });
    const over = (e) => custom && !p.to && e.target.dataset.day && preview(pop, p, e.target.dataset.day);
    pop.addEventListener("mouseover", over);
    pop.addEventListener("focusin", over);
  };
})();
