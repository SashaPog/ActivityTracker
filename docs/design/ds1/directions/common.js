/* Directions for version 2: the numbers all six sketches share. */
(function () {
  const DS = window.DS;
  const D = (window.DIR = { looks: {}, iso: DS.todayIso });
  const NAMES = { none: "Uncategorized", private: "Private time" };

  D.topOf = (id) => (DS.topCat(id) ? DS.topCat(id).id : id === "private" ? "private" : "none");
  D.catName = (id) => (DS.cat(id) ? DS.cat(id).name : NAMES[id]);

  /* Top-level categories with their apps and sites, most time first. */
  D.tops = function (isos) {
    const out = new Map();
    for (const [id, c] of DS.categoryContents(isos)) {
      const top = D.topOf(id);
      if (!out.has(top)) out.set(top, { id: top, name: D.catName(top), used: 0, items: [] });
      const t = out.get(top);
      t.used += c.used;
      t.items.push(...c.items);
    }
    const list = [...out.values()].sort((a, b) => b.used - a.used);
    list.forEach((t) => t.items.sort((a, b) => b.used - a.used));
    return list;
  };

  D.runs = (iso, min) => DS.stretches(iso, min, (seg) => D.topOf(DS.catOf(seg).cat));
  D.inside = DS.namesIn;
  D.now = function () {
    const segs = DS.day(DS.todayIso).segs;
    return segs[segs.length - 1];
  };
  D.nav = (names, current) => names.map((n) => `<span class="${n === current ? "on" : ""}">${n}</span>`).join("");
})();
