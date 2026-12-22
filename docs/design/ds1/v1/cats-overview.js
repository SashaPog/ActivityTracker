/* Version 1 "Classic": the overview of the categories screen (§9.5): where the
   time went, what is inside a category and which rule put it there. */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;
  const NONE = { id: "none", name: "Uncategorized", color: "--track-strong" };
  const PRIVATE = { id: "private", name: "Private time", color: "--state-desktop" };
  const info = (id) => DS.cat(id) || (id === "private" ? PRIVATE : NONE);
  const childrenOf = (id) => DS.categories.filter((c) => c.parent === id);
  const family = (id) => [id, ...childrenOf(id).flatMap((c) => family(c.id))];

  const usedIn = (contents, ids) => ids.reduce((sum, id) => sum + (contents.get(id) ? contents.get(id).used : 0), 0);

  /* ---- the cards ---- */
  function card(c, contents, total) {
    const ids = family(c.id);
    const used = usedIn(contents, ids);
    const top = ids.flatMap((id) => (contents.get(id) ? contents.get(id).items : [])).sort((a, b) => b.used - a.used).slice(0, 3);
    const names = top.length ? top.map((r) => DS.esc(r.name)).join(", ") : "Nothing in this period";
    return `<button class="card co-card" data-act="co-open" data-id="${c.id}" aria-pressed="${S.catOpen === c.id}"><span class="co-name"><i class="sw" style="background:var(${c.color})"></i>${DS.esc(c.name)}<span class="faint">${DS.pct(used, total)} %</span></span>
      <b class="co-time">${DS.fmt(used)}</b><span class="co-bar"><i style="width:${total ? (used / total) * 100 : 0}%;background:var(${c.color})"></i></span><span class="faint co-top">${names}</span></button>`;
  }
  function cards(contents, total) {
    const roots = DS.categories.filter((c) => !c.parent);
    const extra = [NONE, PRIVATE].filter((c) => contents.has(c.id));
    const all = roots.concat(extra).sort((a, b) => usedIn(contents, family(b.id)) - usedIn(contents, family(a.id)));
    return `<div class="co-cards">${all.map((c) => card(c, contents, total)).join("")}</div>`;
  }

  /* ---- what is inside one category ---- */
  function ruleCell(r) {
    if (r.kind === "alias") return `<span class="faint">set on the alias, in Privacy</span>`;
    if (r.kind === "private") return `<span class="faint">no details are kept</span>`;
    return [...r.rules].map((rule) => (rule ? `<button class="link-btn" data-act="rule-edit" data-id="${rule.id}" title="Edit this rule">${V.condName[rule.cond]}: <span class="mono">${DS.esc(rule.pat)}</span></button>` : `<span class="faint">no rule yet</span>`)).join("<br>");
  }
  function pages(r) {
    const rows = r.pages.map((p) => `<li class="tl-row"><span class="name" title="${DS.esc(p.url)}">${DS.esc(p.title || "No title")}</span><span class="time">${DS.fmt(p.used)}</span></li>`).join("");
    return `<tr class="co-pages"><td colspan="4"><ul class="kids">${rows}</ul></td></tr>`;
  }
  function itemRow(r, catId) {
    const key = `co:${catId}:${r.key}`;
    const open = S.open[key];
    const chev = r.pages.length ? `<button class="chev ${open ? "open" : ""}" data-act="toggle" data-key="${DS.esc(key)}" aria-expanded="${!!open}" aria-label="Pages of ${DS.esc(r.name)}">${DS.icon("chevron", 14)}</button>` : `<span class="chev-space"></span>`;
    const real = r.kind !== "alias" && r.kind !== "private";
    const move = real ? `<button class="btn small" data-act="co-move" data-kind="${r.kind}" data-value="${DS.esc(r.kind === "site" ? r.name : r.exe)}" data-cat="${catId}">${catId === "none" ? "Choose category…" : "Move…"}</button>` : "";
    return `<tr><td><span class="co-item">${chev}${V.tile(r)}<span>${DS.esc(r.name)}</span></span></td><td>${ruleCell(r)}</td><td class="nowrap co-num">${DS.fmt(r.used)}</td><td class="co-num">${move}</td></tr>${open ? pages(r) : ""}`;
  }
  function group(id, contents, titled) {
    const c = contents.get(id);
    if (!c) return "";
    const head = titled ? `<tr class="co-group"><th colspan="2" scope="rowgroup"><i class="sw" style="background:var(${info(id).color})"></i> ${DS.esc(info(id).name)}</th><th class="co-num">${DS.fmt(c.used)}</th><th></th></tr>` : "";
    return `<tbody>${head}${c.items.map((r) => itemRow(r, id)).join("")}</tbody>`;
  }

  function perDay(ids, isos, color) {
    const days = isos.filter((iso) => iso <= DS.todayIso);
    if (days.length < 2) return "";
    const values = days.map((iso) => usedIn(DS.categoryContents([iso]), ids));
    return `<h3 class="card-sub">Day by day</h3><div style="--bar:var(${color})">${V.periodBars(days, values, (v) => DS.fmt(v), "Time per day")}</div>`;
  }
  function detail(contents, isos) {
    const c = info(S.catOpen);
    const ids = family(c.id);
    const real = !!DS.cat(c.id);
    const add = real ? `<button class="btn primary" data-act="co-add" data-id="${c.id}">${DS.icon("plus", 16)}Add an app or site</button>` : "";
    const groups = ids.map((id) => group(id, contents, ids.length > 1)).join("");
    const table = groups
      ? `<table class="table co-table"><thead><tr><th>App or site</th><th>Why it is here</th><th class="co-num">Time</th><th></th></tr></thead>${groups}</table>`
      : `<p class="muted">Nothing in ${DS.esc(c.name)} in this period.${real ? " Add an app or site, or pick a longer period." : ""}</p>`;
    return `<section class="card co-detail" id="co-detail"><div class="card-head"><h2 class="card-title"><i class="sw" style="background:var(${c.color})"></i>${DS.esc(c.name)}</h2><span class="faint">${DS.fmt(usedIn(contents, ids))}</span><span class="grow"></span>${add}</div>${table}${perDay(ids, isos, c.color)}</section>`;
  }

  V.catsOverview = function () {
    const isos = DS.rangeDays(S.range, S.iso);
    const contents = DS.categoryContents(isos);
    const total = [...contents.values()].reduce((sum, c) => sum + c.used, 0);
    const known = S.catOpen && (DS.cat(S.catOpen) ? !DS.cat(S.catOpen).parent : contents.has(S.catOpen));
    if (!known) S.catOpen = DS.categories.filter((c) => !c.parent).sort((a, b) => usedIn(contents, family(b.id)) - usedIn(contents, family(a.id)))[0].id;
    return cards(contents, total) + detail(contents, isos);
  };

  Object.assign(V.actions, {
    "co-open"(el) {
      S.catOpen = el.dataset.id;
      V.render();
      document.querySelector(`[data-act="co-open"][data-id="${S.catOpen}"]`).focus({ preventScroll: true });
      document.getElementById("co-detail").scrollIntoView({ block: "nearest" });
    },
    "co-add"(el) {
      V.ruleDialog({ cond: "app", pat: "", cat: el.dataset.id });
    },
    "co-move"(el) {
      const { kind, value, cat } = el.dataset;
      const cond = kind === "site" ? "domain" : "app";
      const own = DS.catRules.find((r) => r.cond === cond && r.pat.toLowerCase() === value.toLowerCase() && !r.title);
      V.ruleDialog(own || { cond, pat: value, cat: cat === "none" ? "" : cat }, own);
    },
  });
})();
