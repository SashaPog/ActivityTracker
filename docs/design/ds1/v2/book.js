/* Version 2 "Ledger": the timeline as a day book. A row is one stretch; longer
   stretches are taller, short ones keep a readable height. */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;
  const GROUPS = [["category", "Categories"], ["app", "Apps and sites"], ["title", "Every window"]];
  S.bookBy = S.bookBy || "app";
  S.tl.view = "book";
  V.TL_VIEWS.unshift(["book", "Day book"]);

  const KEYS = {
    category: (seg) => (S.catsOn ? DS.catOf(seg).cat || "none" : DS.label(seg).key),
    app: (seg) => DS.label(seg).key,
    title: (seg) => DS.label(seg).key + seg.title,
  };
  const catOfSeg = (seg) => {
    const id = DS.catOf(seg).cat;
    return id === "private" ? "Private time" : DS.cat(id) ? DS.cat(id).name : "Uncategorized";
  };

  /* The longest segment stands for the row in the side panel. */
  const mainSeg = (r) => r.segs.reduce((a, b) => (b.e - b.s > a.e - a.s ? b : a));
  function words(r) {
    const seg = mainSeg(r);
    const lab = DS.label(seg);
    const open = lab.kind !== "alias" && lab.kind !== "private";
    if (S.bookBy === "category") return [S.catsOn ? catOfSeg(seg) : lab.name, V.namesOf(r, 3)];
    const titles = [...new Set(r.segs.map((s) => s.title).filter((t) => t && t !== lab.name))];
    return [lab.name, open ? titles.slice(0, 2).join(", ") + (titles.length > 2 ? ` and ${titles.length - 2} more` : "") : ""];
  }
  function states(r) {
    const sum = { a: 0, p: 0, k: 0 };
    r.segs.forEach((s) => (sum[s.st] += s.e - s.s));
    const names = Object.keys(sum).filter((k) => sum[k]);
    return names.map((k) => (names.length > 1 ? `${V.STATE_NAME[k]} ${DS.fmt(sum[k])}` : V.STATE_NAME[k])).join(", ");
  }

  function row(r, bg) {
    if (r.id === "away") return `<li class="book-away"><time>${DS.hhmm(r.s)}</time><span></span><span>Away for ${DS.fmt(r.e - r.s)}</span></li>`;
    const seg = mainSeg(r);
    const height = Math.max(52, Math.min(170, (r.e - r.s) / 42));
    const bars = r.segs.map((s) => `<i class="st-${s.st}" style="flex:${s.e - s.s};--c:${V.tlColor(s)}"></i>`).join("");
    const [name, more] = words(r);
    const behind = bg.filter((b) => b.s < r.e && b.e > r.s).map((b) => b.site);
    const music = behind.length ? `<small>${DS.icon("music", 13)} ${DS.esc(behind[0])} in the background</small>` : "";
    const cat = S.catsOn && S.bookBy !== "category" && catOfSeg(seg) !== name ? `<span>${DS.esc(catOfSeg(seg))}</span>` : "";
    const on = S.tl.sel && S.tl.sel.s >= r.s && S.tl.sel.s < r.e;
    return `<li><button class="book-row" data-act="book-pick" data-s="${seg.s}" aria-pressed="${!!on}" style="min-height:${height}px"><time>${DS.hhmm(r.s)}</time><span class="book-bar">${bars}</span><span class="book-what"><b>${DS.esc(name)}</b><span>${DS.esc(more)}</span>${music}</span><span class="book-state">${cat}<span>${states(r)}</span></span><strong>${DS.fmt(r.e - r.s)}</strong></button></li>`;
  }

  function controls() {
    const by = GROUPS.map(([v, l]) => `<button data-act="book-by" data-v="${v}" aria-pressed="${S.bookBy === v}">${l}</button>`).join("");
    const color = S.catsOn ? `<span class="grow"></span><div class="seg">${[["cat", "Color by category"], ["state", "By state"]].map(([v, l]) => `<button data-act="tl-by" data-v="${v}" aria-pressed="${S.tl.by === v}">${l}</button>`).join("")}</div>` : "";
    return `<div class="row">${V.tlViews()}<div class="seg">${by}</div>${color}</div>`;
  }

  const classic = V.screens.timeline.render;
  V.screens.timeline.render = function () {
    if (S.tl.view !== "book" || DS.empty) return classic();
    S.range = "day";
    const head = V.header({ ranges: false, title: S.iso === DS.todayIso ? "Timeline · Today" : "Timeline" });
    const runs = DS.stretches(S.iso, S.bookBy === "category" ? 300 : 0, KEYS[S.bookBy]);
    const { bg, segs } = DS.day(S.iso);
    if (!segs.includes(S.tl.sel)) S.tl.sel = null;
    const list = runs.length ? `<ol class="book">${runs.map((r) => row(r, bg)).join("")}</ol>` : `<p class="muted">No data for this day.</p>`;
    return `${head}${controls()}<div class="book-layout">${list}${V.tlPanel()}</div>`;
  };

  Object.assign(V.actions, {
    "book-by"(el) {
      S.bookBy = el.dataset.v;
      V.render();
    },
    "book-pick"(el) {
      const s = Number(el.dataset.s);
      const same = S.tl.sel && S.tl.sel.s === s;
      S.tl.sel = same ? null : DS.day(S.iso).segs.find((x) => x.s === s);
      V.render();
      document.querySelector(`.book-row[data-s="${s}"]`).focus({ preventScroll: true });
    },
  });
})();
