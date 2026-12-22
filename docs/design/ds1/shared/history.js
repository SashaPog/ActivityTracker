/* DS.1 prototype: what the tracker has already recorded, for the search in the
   rule forms and for the categories overview. Names come from DS.label, so
   hidden names stay out until the PIN is entered. */
(function () {
  const DS = window.DS;
  const REAL = ["app", "browser", "game", "site"];

  /* A row per app or site; a site holds its pages, one per address. */
  function addTo(map, seg) {
    const lab = DS.label(seg);
    if (!map.has(lab.key)) map.set(lab.key, { ...lab, exe: seg.app && DS.apps[seg.app].exe, used: 0, pages: new Map(), cats: new Map() });
    const r = map.get(lab.key);
    const d = seg.e - seg.s;
    r.used += d;
    const cat = DS.catOf(seg).cat;
    r.cats.set(cat, (r.cats.get(cat) || 0) + d);
    if (lab.kind === "site") addPage(r.pages, seg, d);
    return r;
  }
  function addPage(pages, seg, d) {
    const url = DS.urlOf(seg.site, seg.title);
    if (!pages.has(url)) pages.set(url, { url, titles: new Map(), used: 0 });
    const p = pages.get(url);
    p.used += d;
    p.titles.set(seg.title, (p.titles.get(seg.title) || 0) + d);
  }
  const byTime = (map) => [...map.values()].sort((a, b) => b.used - a.used);
  const longest = (titles) => [...titles.entries()].sort((a, b) => b[1] - a[1])[0][0];
  const finish = (r) => ({
    ...r,
    cat: [...r.cats.entries()].sort((a, b) => b[1] - a[1])[0][0],
    pages: byTime(r.pages).filter((p) => p.url !== r.name).map((p) => ({ url: p.url, title: longest(p.titles), used: p.used })),
  });
  const usedSegs = (isos) => isos.flatMap((iso) => DS.day(iso).segs).filter(DS.isUsed);
  DS.allDays = () => DS.daysBetween(DS.FIRST_DAY, DS.todayIso);

  /* Every recorded app and site, most time first. */
  DS.recorded = function () {
    const map = new Map();
    usedSegs(DS.allDays()).forEach((seg) => addTo(map, seg));
    return byTime(map).filter((r) => REAL.includes(r.kind)).map(finish);
  };

  /* The search of the rule forms: at most `max` rows; a site also matches by
     the titles and addresses of its pages (`hit` = the pages that match). */
  DS.findRecorded = function (list, query, max) {
    const q = query.trim().toLowerCase();
    const has = (s) => !!s && s.toLowerCase().includes(q);
    const rows = list
      .map((r) => ({ ...r, own: has(r.name) || (r.kind !== "site" && has(r.exe)), hit: r.pages.filter((p) => has(p.title) || has(p.url)) }))
      .filter((r) => r.own || r.hit.length)
      .sort((a, b) => b.own - a.own || b.used - a.used);
    return { rows: rows.slice(0, max), more: Math.max(0, rows.length - max) };
  };

  /* What a condition covers in the history: rows with their time. */
  DS.coveredBy = function (test) {
    const map = new Map();
    usedSegs(DS.allDays())
      .filter((seg) => REAL.includes(DS.label(seg).kind) && test(DS.activityOf(seg)))
      .forEach((seg) => addTo(map, seg));
    return byTime(map);
  };

  /* The categories overview: category id → {used, items}; an item is an app or
     a site with the rule that put it there. One site can stand in several. */
  DS.categoryContents = function (isos) {
    const cats = new Map();
    for (const seg of usedSegs(isos)) {
      const { cat, winner } = DS.catOf(seg);
      const id = cat || "none";
      if (!cats.has(id)) cats.set(id, { used: 0, items: new Map() });
      const c = cats.get(id);
      c.used += seg.e - seg.s;
      const row = addTo(c.items, seg);
      row.rules = (row.rules || new Set()).add(winner && winner.cat ? winner : null);
    }
    cats.forEach((c) => (c.items = byTime(c.items).map(finish)));
    return cats;
  };
})();
