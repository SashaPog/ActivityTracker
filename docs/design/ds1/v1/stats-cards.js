/* Version 1 "Classic": focus, switches and the heatmap of Detailed (§8, 7.5).
   A day shows its own course; a longer period shows days and averages. */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;
  const sum = (list) => list.reduce((a, b) => a + b, 0);

  const card = (icon, title, note, help, body) =>
    `<section class="card"><div class="card-head"><h2 class="card-title">${DS.icon(icon)}${title}</h2><span class="grow"></span><span class="faint">${note}</span></div><p class="card-help">${help}</p>${body}</section>`;

  function sessionName(f) {
    const c = S.catsOn ? DS.cat(f.key) : null;
    return { name: c ? c.name : DS.label(f.seg).name, color: c ? `var(${c.color})` : "var(--state-active)" };
  }
  function sessionRow(f, withDay) {
    const n = sessionName(f);
    return `<li class="focus-row"><i class="sw" style="background:${n.color}"></i><span>${DS.esc(n.name)}</span><span class="muted">${withDay ? DS.shortDate(f.iso) + " · " : ""}${DS.hhmm(f.s)}–${DS.hhmm(f.e)}</span><b>${DS.fmt(f.e - f.s)}</b></li>`;
  }
  const facts = (list) => `<div class="stat-facts">${list.map(([label, v]) => `<div><span class="muted">${label}</span><b>${v}</b></div>`).join("")}</div>`;

  function focusCard(days) {
    const all = days.flatMap((iso) => DS.focusSessions(iso).map((f) => ({ ...f, iso })));
    const what = S.catsOn ? "one category" : "one app";
    const help = `Time you stayed with ${what} for 25 minutes or more without a break. Going AFK ends it.`;
    const none = `<p class="muted">No stretch of 25 minutes or more ${days.length === 1 ? "yet" : "in this period"}.</p>`;
    if (!all.length) return card("focus", "Focus sessions", "", help, none);
    if (days.length === 1) return card("focus", "Focus sessions", `${all.length} on this day`, help, `<ul class="focus-list">${all.map((f) => sessionRow(f)).join("")}</ul>`);
    const lengths = all.map((f) => f.e - f.s);
    const top = all.slice().sort((a, b) => b.e - b.s - (a.e - a.s)).slice(0, 3);
    const counts = days.map((iso) => all.filter((f) => f.iso === iso).length);
    const body = `${facts([["Sessions", all.length], ["Average", DS.fmt(sum(lengths) / all.length)], ["Longest", DS.fmt(Math.max(...lengths))]])}
      ${V.periodBars(days, counts, (n) => `${n} sessions`, "Focus sessions per day")}<h3 class="card-sub">Longest three</h3><ul class="focus-list">${top.map((f) => sessionRow(f, true)).join("")}</ul>`;
    return card("focus", "Focus sessions", "per day", help, body);
  }

  function switchCard(days, used) {
    const hours = days.map((iso) => DS.switchesPerHour(iso));
    const perDay = hours.map(sum);
    const total = sum(perDay);
    const help = "How often you moved to another app or site. A tall bar means your attention jumped a lot.";
    const nums = facts([["In total", total], ["Per hour of use", used ? Math.round((total / (used / 3600)) * 10) / 10 : 0]]);
    const bars = days.length === 1 ? V.hourBars(hours[0], "Switches per hour") : V.periodBars(days, perDay, (n) => `${n} switches`, "Switches per day");
    return card("swap", "Switching between apps", days.length === 1 ? "per hour" : "per day", help, nums + bars);
  }

  /* isos: the days of the range; days after today are left out. */
  V.statsCards = function (isos, used) {
    const days = isos.filter((iso) => iso <= DS.todayIso);
    const two = `<div class="grid g2">${focusCard(days)}${switchCard(days, used)}</div>`;
    if (days.length === 1) return two;
    const help = "The brighter a square, the more you used the PC in that hour. Averages over the days with data.";
    return two + card("calendar", "When you use the PC", `average of ${days.filter((d) => DS.day(d).segs.length).length} days`, help, V.heatmap(days));
  };
})();
