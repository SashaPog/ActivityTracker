/* Version 1 "Classic": the categories screen (§9.5). "Overview" is in
   cats-overview.js; here "Edit": tree, rules with the test box,
   Uncategorized, drag and drop, delete with preview. */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;
  S.catTab = S.catTab || "tree";
  const WEEK = () => DS.rangeDays("week", DS.todayIso);
  S.catView = S.catView || "overview";
  const condName = V.condName = { app: "App", domain: "Site", url_prefix: "Address", title: "Title", genre: "Genre", app_kind: "App kind" };

  function catTimes() {
    const m = new Map();
    for (const c of DS.totals(WEEK()).cats) {
      let x = DS.cat(c.id);
      while (x) {
        m.set(x.id, (m.get(x.id) || 0) + c.used);
        x = DS.cat(x.parent);
      }
    }
    return m;
  }

  function tree() {
    const times = catTimes();
    const node = (c, depth) => {
      const kids = DS.categories.filter((k) => k.parent === c.id);
      return `<li class="cat-row" draggable="true" data-cat="${c.id}" style="--depth:${depth}"><span class="drag" aria-hidden="true">${DS.icon("drag", 14)}</span>
        <button class="cat-color" style="background:var(${c.color})" data-act="cat-color" data-id="${c.id}" aria-label="Color of ${c.name}"></button>
        <span class="cat-name">${DS.esc(c.name)}</span><span class="chip" title="Default productivity"><i class="sw" style="background:var(--level-${c.level})"></i>${DS.levels[c.level]}</span>
        <span class="cat-time">${DS.fmt(times.get(c.id) || 0)}</span><button class="btn icon-btn" data-act="cat-menu" data-id="${c.id}" aria-label="${c.name} options">${DS.icon("more", 16)}</button></li>${kids.map((k) => node(k, depth + 1)).join("")}`;
    };
    const roots = DS.categories.filter((c) => !c.parent);
    return `<ul class="cat-tree">${roots.map((c) => node(c, 0)).join("")}</ul>`;
  }

  function sources() {
    const tot = DS.totals(WEEK());
    const items = tot.apps.concat(tot.browser).filter((r) => r.kind === "app" || r.kind === "site" || r.kind === "browser").sort((a, b) => b.used - a.used).slice(0, 10);
    return items
      .map((r) => {
        const cat = DS.catOf(r.kind === "site" ? { app: "chrome", site: r.key } : { app: r.key }).cat;
        return `<li class="src" draggable="true" data-src="${DS.esc(r.key)}" data-kind="${r.kind}">${V.tile(r)}<span>${DS.esc(r.name)}</span><span class="chip">${cat ? DS.cat(cat).name : "Uncategorized"}</span><span class="faint">${DS.fmt(r.used)}</span></li>`;
      })
      .join("");
  }

  function levelsCard() {
    return `<section class="card"><div class="card-head"><h2 class="card-title">Productivity levels</h2></div><p class="faint">Always five, in this order. Rename them to your words.</p>
      <ol class="levels">${DS.levels.map((n, i) => `<li><i class="sw" style="background:var(--level-${i})"></i><input type="text" value="${DS.esc(n)}" data-level="${i}" aria-label="Name of level ${i + 1}"></li>`).join("")}</ol></section>`;
  }

  function treeTab() {
    return `<div class="cats-layout"><section class="card"><div class="card-head"><h2 class="card-title">Categories</h2><span class="faint">time this week</span><span class="grow"></span><button class="btn" data-act="cat-new">${DS.icon("plus", 16)}New category</button></div>
      ${tree()}<p class="faint">Drag a category onto another to move it. Drop an app or site from the right to make a rule.</p></section>
      <div class="stack"><section class="card"><div class="card-head"><h2 class="card-title">Drag onto a category</h2></div><ul class="src-list">${sources()}</ul></section>${levelsCard()}</div></div>`;
  }

  /* ---- rules ---- */
  function conflicts() {
    const out = new Map();
    for (const iso of WEEK())
      for (const seg of DS.day(iso).segs) {
        if (!DS.isUsed(seg) || seg.alias || seg.priv) continue;
        const r = DS.resolve(DS.activityOf(seg));
        if (!r.winner) continue;
        for (const o of r.others) if (o !== r.winner && o.cat && r.winner.cat && o.cat !== r.winner.cat) out.set(o.id, r.winner);
      }
    return out;
  }
  function rulesTab() {
    const lost = conflicts();
    const rows = DS.catRules
      .map((r) => {
        const action = [r.cat ? `<span class="chip"><i class="sw" style="background:var(${DS.cat(r.cat).color})"></i>${DS.cat(r.cat).name}</span>` : "", r.level !== undefined ? `<span class="chip"><i class="sw" style="background:var(--level-${r.level})"></i>${DS.levels[r.level]}</span>` : ""].join(" ");
        const l = lost.get(r.id);
        const conflict = l ? `<div class="faint">Loses to <span class="mono">${DS.esc(l.pat)}</span> · <button class="link-btn" data-act="rule-up" data-id="${r.id}">Move this rule up</button></div>` : "";
        return `<tr class="${r.off ? "off" : ""}"><td>${condName[r.cond]}</td><td><span class="mono">${DS.esc(r.pat)}</span>${r.title ? ` <span class="faint">+ title “${DS.esc(r.title)}”</span>` : ""}${conflict}</td><td>${action}</td>
          <td>${r.rank ? r.rank : "—"}</td><td>${r.seed ? '<span class="chip">seed</span>' : ""}</td><td class="nowrap"><button class="btn icon-btn" data-act="rule-edit" data-id="${r.id}" aria-label="Edit">${DS.icon("edit", 15)}</button><button class="btn icon-btn" data-act="rule-del" data-id="${r.id}" aria-label="Delete">${DS.icon("trash", 15)}</button></td></tr>`;
      })
      .join("");
    return `<section class="card"><div class="card-head"><h2 class="card-title">Test a rule</h2></div>
      <div class="row"><input type="search" class="grow" data-test placeholder="Type an app, an address or a title, e.g. youtube.com/@mitocw/lecture-1"></div><div data-test-out class="test-out"></div></section>
      <section class="card"><div class="card-head"><h2 class="card-title">Rules</h2><span class="faint">narrower wins: address › genre › site › title › app › app kind</span><span class="grow"></span><button class="btn primary" data-act="rule-new">${DS.icon("plus", 16)}New rule</button></div>
      <table class="table"><thead><tr><th>When</th><th>Pattern</th><th>Sets</th><th>Rank</th><th></th><th></th></tr></thead><tbody>${rows}</tbody></table></section>`;
  }
  function testOut(q) {
    if (!q) return "";
    const act = /\.exe$/i.test(q) ? { exe: q, kind: kindOfExe(q) } : q.includes(".") ? { site: q.split("/")[0].replace(/^www\./, ""), url: q, genre: DS.genres[q.split("/")[0]] } : { title: q };
    const r = DS.resolve(act);
    const win = r.winner ? `<b>${condName[r.winner.cond]} <span class="mono">${DS.esc(r.winner.pat)}</span></b> → ${r.cat ? DS.cat(r.cat).name : "Uncategorized"} · ${DS.levels[r.level]}` : `No rule matches → <b>Uncategorized</b> · Neutral`;
    const others = r.others.filter((o) => o !== r.winner).map((o) => `<li>${condName[o.cond]} <span class="mono">${DS.esc(o.pat)}</span></li>`).join("");
    return `<div class="test-win">${win}</div>${others ? `<div class="faint">Also matches:</div><ul class="faint">${others}</ul>` : ""}${act.genre ? `<div class="faint">Stored genre: ${act.genre}</div>` : ""}`;
  }
  const kindOfExe = (exe) => (Object.values(DS.apps).find((a) => a.exe.toLowerCase() === exe.toLowerCase()) || {}).kind;

  /* ---- uncategorized ---- */
  function uncatTab() {
    const tot = DS.totals(DS.allDays());
    const rows = tot.apps.concat(tot.browser, tot.games).filter((r) => r.kind !== "alias" && r.kind !== "private").filter((r) => !DS.catOf(r.kind === "site" ? { app: "chrome", site: r.key } : { app: r.key }).cat).sort((a, b) => b.used - a.used);
    if (!rows.length) return `<section class="card empty"><h3>Everything has a category</h3><p>New apps and sites show up here until a rule covers them.</p></section>`;
    const list = rows.map((r) => `<li class="uc-row"><input type="checkbox" data-uc="${DS.esc(r.key)}" data-kind="${r.kind}" aria-label="Select ${DS.esc(r.name)}">${V.tile(r)}<span class="grow">${DS.esc(r.name)}</span><span class="muted">${DS.fmt(r.used)}</span></li>`).join("");
    const opts = DS.categories.map((c) => `<option value="${c.id}">${c.parent ? "↳ " : ""}${c.name}</option>`).join("");
    return `<section class="card"><div class="card-head"><h2 class="card-title">Uncategorized</h2><span class="faint">all days, most time first</span><span class="grow"></span>
      <select data-uc-cat aria-label="Category">${opts}</select><button class="btn primary" data-act="uc-assign">Assign selected</button></div><ul class="uc-list">${list}</ul>
      <p class="faint">Each assignment makes a rule (an app → app rule, a site → site rule), as dragging does.</p></section>`;
  }

  function render() {
    const tabs = [["tree", "Tree"], ["rules", "Rules"], ["uncat", "Uncategorized"]];
    const part = (k, l) => `<button role="tab" data-act="cat-view" data-v="${k}" aria-selected="${S.catView === k}">${l}</button>`;
    const parts = `<div class="tabs" role="tablist" aria-label="Categories">${part("overview", "Overview")}${part("edit", "Edit categories and rules")}</div>`;
    const plain = `<header class="topbar"><div><h1 class="title">Categories</h1><div class="subtitle">What each piece of time was, and how useful it was to you</div></div></header>`;
    const emptyNote = DS.empty ? `<p class="note">${DS.icon("info", 16)}<span>The seed categories and rules are ready. Time fills in as you use the PC.</span></p>` : "";
    if (S.catsOn && S.catView === "overview") return V.header({ title: "Categories" }) + parts + emptyNote + V.catsOverview();
    const head = !S.catsOn ? plain : plain + parts + `<div><div class="seg">${tabs.map(([k, l]) => `<button data-act="cat-tab" data-v="${k}" aria-pressed="${S.catTab === k}">${l}</button>`).join("")}</div></div>`;
    if (!S.catsOn) return head + `<section class="card empty"><h3>The Categories module is off</h3><p>Its data is kept and hidden. Turn it on in Settings → Modules.</p></section>`;
    const body = S.catTab === "rules" ? rulesTab() : S.catTab === "uncat" ? uncatTab() : treeTab();
    return head + emptyNote + body;
  }

  function mount(root) {
    const test = root.querySelector("[data-test]");
    if (test) test.addEventListener("input", () => (root.querySelector("[data-test-out]").innerHTML = testOut(test.value.trim())));
    root.querySelectorAll("[data-level]").forEach((i) => i.addEventListener("change", () => (DS.levels[i.dataset.level] = i.value || DS.levels[i.dataset.level])));
    let dragged = null;
    root.addEventListener("dragstart", (e) => (dragged = e.target.closest("[data-src],[data-cat]")));
    root.addEventListener("dragover", (e) => {
      const row = e.target.closest(".cat-row");
      if (row && dragged) e.preventDefault(), row.classList.add("drop");
    });
    root.addEventListener("dragleave", (e) => e.target.closest(".cat-row") && e.target.closest(".cat-row").classList.remove("drop"));
    root.addEventListener("drop", (e) => {
      const row = e.target.closest(".cat-row");
      if (!row || !dragged) return;
      e.preventDefault();
      if (dragged.dataset.cat) return moveCat(dragged.dataset.cat, row.dataset.cat);
      const site = dragged.dataset.kind === "site";
      const key = dragged.dataset.src;
      V.ruleDialog({ cond: site ? "domain" : "app", pat: site ? key : DS.apps[key].exe, cat: row.dataset.cat });
    });
  }
  function moveCat(id, to) {
    let x = DS.cat(to);
    while (x) if (x.id === id) return;
    else x = DS.cat(x.parent);
    DS.cat(id).parent = to;
    V.render();
  }

  function deleteDialog(c) {
    const opts = DS.categories.filter((x) => x.id !== c.id).map((x) => `<option value="${x.id}">${x.name}</option>`).join("");
    const body = `<p>Where does the time of <b>${c.name}</b> go?</p>
      <label class="radio-card"><input type="radio" name="to" value="other" checked><b>To another category</b><select name="other">${opts}</select><span class="faint">its rules and aliases point there</span></label>
      <label class="radio-card"><input type="radio" name="to" value="none"><b>Without category</b><span class="faint">its rules lose the category; the other rules decide that time again</span></label>
      <div class="field">Preview<div data-preview></div></div><p class="faint">Its children move one level up. Deleting cannot be undone.</p>`;
    const change = (d) => (rules) => {
      const none = d.querySelector("[name=to]:checked").value === "none";
      const to = d.querySelector("[name=other]").value;
      return rules.map((r) => (r.cat === c.id ? (none ? { ...r, cat: undefined } : { ...r, cat: to }) : r)).filter((r) => r.cat || r.level !== undefined);
    };
    V.dialog(`Delete ${c.name}?`, body, [["Cancel"], ["Delete", (d) => {
      DS.catRules = V.previewRules(change(d)).after;
      DS.categories.forEach((k) => k.parent === c.id && (k.parent = c.parent));
      DS.categories.splice(DS.categories.indexOf(c), 1);
      V.render();
      V.toast(`${c.name} deleted`);
    }, "primary danger"]], (d) => {
      const upd = () => (d.querySelector("[data-preview]").innerHTML = V.previewHtml(V.previewRules(change(d))));
      d.addEventListener("change", upd);
      upd();
    });
  }

  Object.assign(V.actions, {
    "cat-view"(el) {
      S.catView = el.dataset.v;
      V.render();
    },
    "cat-tab"(el) {
      S.catTab = el.dataset.v;
      V.render();
    },
    "cat-menu"(el) {
      const c = DS.cat(el.dataset.id);
      const lv = DS.levels.map((n, i) => [`Default: ${n}`, () => ((c.level = i), V.render()), c.level === i]);
      V.menu(el, [["Rename", () => rename(c)], ["Add a child", () => addCat(c.id)], "Default productivity", ...lv, ["Delete…", () => deleteDialog(c)]]);
    },
    "cat-color"(el) {
      const c = DS.cat(el.dataset.id);
      V.menu(el, [...Array(11).keys()].map((i) => [`Color ${i + 1}`, () => ((c.color = `--cat-${i + 1}`), V.render()), c.color === `--cat-${i + 1}`]));
    },
    "cat-new"() {
      addCat(null);
    },
    "rule-new"() {
      V.ruleDialog();
    },
    "rule-edit"(el) {
      const r = DS.catRules.find((x) => x.id === Number(el.dataset.id));
      V.ruleDialog(r, r);
    },
    "rule-del"(el) {
      const id = Number(el.dataset.id);
      const p = V.previewRules((rules) => rules.filter((r) => r.id !== id));
      V.dialog("Delete this rule?", V.previewHtml(p), [["Cancel"], ["Delete", () => V.commitRules(p.after, "Rule deleted"), "primary danger"]]);
    },
    "rule-up"(el) {
      const id = Number(el.dataset.id);
      const top = Math.max(...DS.catRules.map((r) => r.rank || 0));
      const p = V.previewRules((rules) => rules.map((r) => (r.id === id ? { ...r, rank: top + 1 } : r)));
      V.dialog("Move this rule up?", `<p>It will win over the rules it conflicts with.</p>${V.previewHtml(p)}`, [["Cancel"], ["Move up", () => V.commitRules(p.after, "Rule moved up"), "primary"]]);
    },
    "uc-assign"() {
      const cat = document.querySelector("[data-uc-cat]").value;
      const picked = [...document.querySelectorAll("[data-uc]:checked")];
      if (!picked.length) return V.toast("Select one or more entries first");
      const add = picked.map((p, i) => ({ id: 900 + i + DS.catRules.length, cond: p.dataset.kind === "site" ? "domain" : "app", pat: p.dataset.kind === "site" ? p.dataset.uc : DS.apps[p.dataset.uc].exe, cat }));
      const pr = V.previewRules((rules) => rules.concat(add));
      V.dialog(`Make ${add.length} rule${add.length > 1 ? "s" : ""}?`, V.previewHtml(pr), [["Cancel"], ["Save", () => V.commitRules(pr.after, `${add.length} rule${add.length > 1 ? "s" : ""} saved`), "primary"]]);
    },
  });
  function rename(c) {
    V.dialog("Rename category", `<label class="field">Name<input type="text" value="${DS.esc(c.name)}"></label>`, [["Cancel"], ["Save", (d) => ((c.name = d.querySelector("input").value || c.name), V.render()), "primary"]]);
  }
  function addCat(parent) {
    V.dialog(parent ? `New category in ${DS.cat(parent).name}` : "New category", `<label class="field">Name<input type="text" placeholder="e.g. Side project"></label>`, [["Cancel"], ["Add", (d) => {
      const name = d.querySelector("input").value.trim();
      if (!name) return false;
      DS.categories.push({ id: "c" + Date.now(), name, parent, color: "--cat-" + ((DS.categories.length % 11) + 1), level: parent ? DS.cat(parent).level : 2 });
      V.render();
    }, "primary"]]);
  }

  V.screens.categories = { render, mount };
})();
