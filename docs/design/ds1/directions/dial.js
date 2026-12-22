/* Direction B, Dial: the day as a 24-hour clock face, noon on top. */
(function () {
  const DS = window.DS;
  const D = window.DIR;
  let picked = null;

  function ring(iso, r, width, attr) {
    const arcs = D.runs(iso, 0)
      .filter((x) => x.id !== "away")
      .map((x, i) => {
        const len = (x.e - x.s) / 3600;
        return `<circle class="s-${x.id} ${picked === i && attr ? "on" : ""}" r="${r}" pathLength="24" stroke-width="${width}" stroke-dasharray="${len} ${24 - len}" stroke-dashoffset="${-((x.s / 3600) % 24)}" ${attr ? `data-run="${i}"` : ""}><title>${D.catName(x.id)}, ${DS.hhmm(x.s)} to ${DS.hhmm(x.e)}</title></circle>`;
      });
    return `<g transform="rotate(90)" fill="none"><circle class="track" r="${r}" stroke-width="${width}"/>${arcs.join("")}</g>`;
  }
  function hours() {
    return [...Array(24).keys()]
      .map((h) => {
        const a = ((h + 6) / 24) * Math.PI * 2;
        const big = h % 6 === 0;
        return `<text class="${big ? "big" : ""}" x="${Math.cos(a) * 288}" y="${Math.sin(a) * 288 + 5}">${h % 2 ? "" : h}</text>`;
      })
      .join("");
  }
  function hand() {
    const a = DS.nowSec() / 3600 / 24;
    return `<g class="hand" transform="rotate(${a * 360 + 90})"><path d="M196 0H270"/></g>`;
  }
  function middle(runs) {
    const run = picked === null ? null : runs[picked];
    const used = DS.totals([D.iso]).t.used;
    const [name, time, note] = run ? [D.catName(run.id), DS.fmt(run.e - run.s), `${DS.hhmm(run.s)} to ${DS.hhmm(run.e)}`] : D.iso === DS.todayIso ? ["Used today", DS.fmt(used), `now: ${DS.label(D.now()).name}`] : ["Used", DS.fmt(used), DS.longDate(D.iso)];
    return `<g class="mid"><text y="-34">${name}</text><text class="num" y="16">${time}</text><text y="48">${DS.esc(note)}</text></g>`;
  }
  function side(runs) {
    const run = picked === null ? null : runs[picked];
    const rows = run ? D.inside(run.segs) : D.tops([D.iso]);
    const max = rows[0].used;
    const list = rows.map((r) => `<li><span><i class="b-${run ? run.id : r.id}"></i>${DS.esc(r.name)}</span><b>${DS.fmt(r.used)}</b><em class="b-${run ? run.id : r.id}" style="width:${(r.used / max) * 100}%"></em></li>`).join("");
    return `<h2>${run ? "In this stretch" : "Where it went"}</h2><ul>${list}</ul>`;
  }
  function week() {
    const days = DS.rangeDays("week", DS.todayIso).filter((d) => d <= DS.todayIso);
    return days.map((iso) => `<button data-day="${iso}" aria-pressed="${iso === D.iso}"><svg viewBox="-60 -60 120 120" aria-hidden="true">${ring(iso, 44, 18, false)}</svg><span>${DS.DAYS[DS.weekday(iso)]}</span><b>${DS.fmt(DS.totals([iso]).t.used)}</b></button>`).join("");
  }

  D.looks.dial = {
    title: "Циферблат",
    idea: "Доба як годинник на 24 години: полудень угорі, північ унизу. Тиждень це ряд маленьких годинників.",
    tryIt: "клікніть на дугу або на інший день унизу.",
    weak: "місяць і довгі списки в коло не вміщаються, їм потрібен інший вигляд.",
    draw(root) {
      const runs = D.runs(D.iso, 0).filter((r) => r.id !== "away");
      root.innerHTML = `<nav>${D.nav(["Today", "Past days", "Categories", "Privacy", "Settings"], "Today")}</nav>
        <div class="face"><svg viewBox="-310 -310 620 620" role="group" aria-label="The day as a 24-hour dial">${ring(D.iso, 232, 64, true)}${hours()}${D.iso === DS.todayIso ? hand() : ""}${middle(runs)}</svg></div>
        <aside>${side(runs)}</aside><div class="week">${week()}</div>`;
      root.onclick = (e) => {
        const run = e.target.closest("[data-run]");
        const day = e.target.closest("[data-day]");
        if (day) D.iso = day.dataset.day;
        picked = run ? Number(run.dataset.run) : null;
        this.draw(root);
      };
    },
  };
})();
