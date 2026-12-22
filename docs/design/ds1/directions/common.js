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

  /* Stretches of one top-level category; what is shorter than `min` seconds
     joins the stretch before it. Away stands alone. */
  D.runs = function (iso, min) {
    const out = [];
    for (const seg of DS.day(iso).segs) {
      if (seg.st === "d") continue;
      const id = seg.st === "w" ? "away" : D.topOf(DS.catOf(seg).cat);
      const last = out[out.length - 1];
      const joins = last && last.id !== "away" && id !== "away" && (last.id === id || seg.e - seg.s < min);
      if (joins) Object.assign(last, { e: seg.e, segs: last.segs.concat(seg) });
      else out.push({ id, s: seg.s, e: seg.e, segs: [seg] });
    }
    return out;
  };

  /* What was in front during some segments: name → time, most first. */
  D.inside = function (segs) {
    const m = new Map();
    segs.forEach((s) => m.set(DS.label(s).name, (m.get(DS.label(s).name) || 0) + s.e - s.s));
    return [...m.entries()].map(([name, used]) => ({ name, used })).sort((a, b) => b.used - a.used);
  };
  D.now = function () {
    const segs = DS.day(DS.todayIso).segs;
    return segs[segs.length - 1];
  };
  D.nav = (names, current) => names.map((n) => `<span class="${n === current ? "on" : ""}">${n}</span>`).join("");
})();
