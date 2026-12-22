/* DS.1 prototype: what a segment is called, its category, and the totals.
   Every screen reads these, so all numbers agree. */
(function () {
  const DS = window.DS;
  DS.view = { unlocked: false, catsOn: true };
  const USED = ["a", "p", "k"];
  DS.isUsed = (seg) => USED.includes(seg.st);

  /* ---- names, after privacy (§6.3) ---- */
  const hiddenRule = (seg) =>
    seg.app && DS.privacyRules.find((r) => r.level === "hidden" && r.type === "app" && r.pat === DS.apps[seg.app].exe);

  DS.label = function (seg) {
    if (seg.priv) return { name: seg.priv, kind: "private", key: seg.priv };
    if (seg.alias) return { name: seg.alias, kind: "alias", key: "@" + seg.alias };
    const hid = hiddenRule(seg);
    if (hid && !DS.view.unlocked) return { name: hid.alias || "Private time", kind: "alias", key: "@" + hid.alias };
    if (!seg.app) return { name: seg.st === "w" ? "Away" : "Desktop", kind: "none", key: seg.st };
    const app = DS.apps[seg.app];
    if (app.kind === "browser" && seg.site) return { name: seg.site, kind: "site", key: seg.site, app: seg.app };
    return { name: app.name, kind: app.kind, key: seg.app, app: seg.app };
  };
  DS.blockOf = function (seg) {
    if (!seg.app) return "apps";
    const k = DS.apps[seg.app].kind;
    return k === "browser" ? "browser" : k === "game" ? "games" : "apps";
  };

  /* ---- categories (§5.3.2) ---- */
  const ORDER = ["url_prefix", "genre", "domain", "title", "app", "app_kind"];
  const ranked = () =>
    DS.catRules
      .filter((r) => !r.off)
      .slice()
      .sort((a, b) => (b.rank || 0) - (a.rank || 0) || ORDER.indexOf(a.cond) - ORDER.indexOf(b.cond) || !!b.title - !!a.title || a.id - b.id);

  function matches(rule, act) {
    if (rule.title && !(act.title || "").toLowerCase().includes(rule.title.toLowerCase())) return false;
    switch (rule.cond) {
      case "url_prefix":
        return act.url && act.url.startsWith(rule.pat);
      case "genre":
        return act.genre && act.genre.toLowerCase() === rule.pat.toLowerCase();
      case "domain":
        return act.site && (act.site === rule.pat || act.site.endsWith("." + rule.pat));
      case "title":
        return act.title && act.title.toLowerCase().includes(rule.pat.toLowerCase());
      case "app":
        return act.exe && act.exe.toLowerCase() === rule.pat.toLowerCase();
      default:
        return act.kind === rule.pat;
    }
  }

  DS.ruleMatches = matches;

  /* An activity from free input (the test box) or a segment. */
  DS.activityOf = (seg) => {
    const app = seg.app ? DS.apps[seg.app] : null;
    return {
      exe: app && app.exe,
      kind: app && app.kind,
      site: seg.site,
      url: DS.urlOf(seg.site, seg.title),
      title: seg.title,
      genre: DS.genres[seg.site],
    };
  };

  DS.resolve = function (act) {
    const all = ranked().filter((r) => matches(r, act));
    const catIdx = all.findIndex((r) => r.cat);
    const levIdx = all.findIndex((r) => r.level !== undefined);
    const cat = catIdx >= 0 ? all[catIdx].cat : null;
    const catObj = DS.cat(cat);
    const useRuleLevel = levIdx >= 0 && (catIdx < 0 || levIdx <= catIdx);
    const level = useRuleLevel ? all[levIdx].level : catObj ? catObj.level : 2;
    return { cat, level, winner: all[catIdx] || all[levIdx] || null, others: all };
  };

  DS.cat = (id) => DS.categories.find((c) => c.id === id) || null;
  DS.catOf = function (seg) {
    if (seg.priv) return { cat: "private", level: 2 };
    if (seg.alias) {
      const a = DS.aliases.find((x) => x.name === seg.alias);
      const c = DS.cat(a && a.cat);
      return { cat: c ? c.id : null, level: c ? c.level : 2 };
    }
    return DS.resolve(DS.activityOf(seg));
  };
  DS.topCat = (id) => {
    let c = DS.cat(id);
    while (c && c.parent) c = DS.cat(c.parent);
    return c;
  };

  /* ---- totals of a set of days ---- */
  function bump(map, key, init, fn) {
    if (!map.has(key)) map.set(key, init());
    fn(map.get(key));
  }
  const row = (lab) => () => ({ ...lab, a: 0, p: 0, k: 0, used: 0, children: new Map() });
  function add(r, seg, d) {
    r[seg.st] += d;
    r.used += d;
  }

  DS.totals = function (isos, opts) {
    const filter = (opts && opts.state) || null;
    const t = { a: 0, p: 0, k: 0, w: 0, d: 0, pending: 0, used: 0, bgWatch: 0, bgAudio: 0 };
    const blocks = { browser: new Map(), apps: new Map(), games: new Map() };
    const blockUsed = { browser: 0, apps: 0, games: 0 };
    const cats = new Map();
    const levels = [0, 0, 0, 0, 0];
    for (const iso of isos) {
      const day = DS.day(iso);
      const now = day.live ? DS.nowSec() : 0;
      for (const seg of day.segs) {
        const d = seg.e - seg.s;
        if (!DS.isUsed(seg)) {
          t[seg.st] += d;
          continue;
        }
        t.used += d;
        const pend = day.live && seg.e === now && seg.st === "a" ? Math.min(DS.PENDING_S, d) : 0;
        t[seg.st] += d - pend;
        t.pending += pend;
        if (filter && seg.st !== filter) continue;
        const lab = DS.label(seg);
        const b = DS.blockOf(seg);
        blockUsed[b] += d;
        bump(blocks[b], lab.key, row(lab), (r) => {
          add(r, seg, d);
          const child = seg.title || "No title";
          if (lab.kind !== "alias" && lab.kind !== "private") bump(r.children, child, row({ name: child }), (c) => add(c, seg, d));
        });
        const c = DS.catOf(seg);
        bump(cats, c.cat || "none", () => ({ id: c.cat, used: 0 }), (x) => (x.used += d));
        levels[c.level] += d;
      }
      for (const b of day.bg) t[b.kind === "watch" ? "bgWatch" : "bgAudio"] += b.e - b.s;
    }
    const sorted = (m) => [...m.values()].sort((x, y) => y.used - x.used);
    return {
      t,
      blockUsed,
      browser: sorted(blocks.browser),
      apps: sorted(blocks.apps),
      games: sorted(blocks.games),
      cats: sorted(cats),
      levels,
    };
  };

  /* Category share by top-level category (a parent includes children). */
  DS.catShare = function (tot) {
    const m = new Map();
    for (const c of tot.cats) {
      const top = c.id === "private" ? { id: "private", name: "Private time", color: "--state-desktop" } : DS.topCat(c.id);
      const key = top ? top.id : "none";
      const base = top || { id: "none", name: "Uncategorized", color: "--track-strong" };
      bump(m, key, () => ({ ...base, used: 0 }), (x) => (x.used += c.used));
    }
    return [...m.values()].sort((a, b) => b.used - a.used);
  };
})();
