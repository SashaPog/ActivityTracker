/* Direction E, Library: apps, sites and games as a collection, like a game
   library: total hours, last time, history of each one. */
(function () {
  const DS = window.DS;
  const D = window.DIR;
  const st = { key: null, kind: "all" };
  const KINDS = [["all", "Everything"], ["game", "Games"], ["app", "Apps"], ["site", "Sites"]];

  const history = (key) => DS.allDays().map((iso) => ({ iso, segs: DS.day(iso).segs.filter((s) => DS.isUsed(s) && DS.label(s).key === key) }));
  const usedOf = (segs) => segs.reduce((s, x) => s + x.e - x.s, 0);
  const lastDay = (h) => h.filter((d) => d.segs.length).pop().iso;
  const when = (iso) => (iso === DS.todayIso ? "today" : iso === DS.addDays(DS.todayIso, -1) ? "yesterday" : DS.shortDate(iso));
  const COVERS = ["#c2412d", "#2563b8", "#8a3fa0", "#b3306b", "#1f7a4d", "#9a5b00", "#0c7489", "#5b4bc4"];
  const color = (r) => COVERS[DS.recorded().findIndex((x) => x.key === r.key) % COVERS.length];

  function shelf(list) {
    const shown = list.filter((r) => st.kind === "all" || r.kind === st.kind || (st.kind === "app" && r.kind === "browser"));
    return shown.map((r) => `<button class="box" data-key="${DS.esc(r.key)}" aria-pressed="${r.key === st.key}" style="--c:${color(r)}"><span class="art">${DS.esc(r.name.slice(0, 2))}</span><b>${DS.esc(r.name)}</b><span>${DS.fmt(r.used)}</span></button>`).join("");
  }
  function hero(r) {
    const h = history(r.key);
    const today = usedOf(h[h.length - 1].segs);
    const active = h.filter((d) => d.segs.length);
    const max = Math.max(...h.map((d) => usedOf(d.segs)));
    const bars = h.map((d) => `<i style="height:${(usedOf(d.segs) / max) * 100}%" title="${DS.shortDate(d.iso)}, ${DS.fmt(usedOf(d.segs))}"></i>`).join("");
    const live = DS.label(D.now()).key === r.key;
    const facts = [["All time", DS.fmt(r.used)], ["Today", today ? DS.fmt(today) : "not used"], ["Days used", `${active.length} of ${h.length}`], ["Usual day", DS.fmt(r.used / active.length)]];
    return `<section class="hero" style="--c:${color(r)}"><div class="big">${DS.esc(r.name)}</div><p>${live ? "Running now" : `Last used ${when(lastDay(h))}`}, in ${D.catName(r.cat || "none")}</p>
      <dl>${facts.map(([k, v]) => `<div><dt>${k}</dt><dd>${v}</dd></div>`).join("")}</dl><div class="days">${bars}</div><div class="ends"><span>${DS.shortDate(h[0].iso)}</span><span>today</span></div></section>`;
  }

  D.looks.library = {
    title: "Бібліотека",
    idea: "Програми, ігри й сайти як колекція, схоже на бібліотеку ігор. У кожної своя сторінка: години за весь час, коли востаннє, історія по днях.",
    tryIt: "клікніть на будь-яку обкладинку або виберіть Games чи Sites.",
    weak: "добре про «що», гірше про «як минув день».",
    draw(root) {
      const list = DS.recorded();
      st.key = st.key || DS.label(D.now()).key;
      root.innerHTML = `<header><nav>${D.nav(["Library", "Days", "Categories", "Privacy", "Settings"], "Library")}</nav><span>Used today ${DS.fmt(DS.totals([DS.todayIso]).t.used)}</span></header>${hero(list.find((r) => r.key === st.key))}
        <div class="filter">${KINDS.map(([k, l]) => `<button data-kind="${k}" aria-pressed="${st.kind === k}">${l}</button>`).join("")}</div><div class="shelf">${shelf(list)}</div>`;
      root.onclick = (e) => {
        const b = e.target.closest("[data-key]");
        const k = e.target.closest("[data-kind]");
        if (b) st.key = b.dataset.key;
        else if (k) st.kind = k.dataset.kind;
        else return;
        this.draw(root);
      };
    },
  };
})();
