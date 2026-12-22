/* Version 1 "Classic": the category rule dialog (§9.5, preview and undo) and
   the privacy rule dialog (§6.2, §6.3), opened from several screens. */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;
  const CONDS = [["app", "App (exe)"], ["domain", "Site (with subdomains)"], ["url_prefix", "Address starts with"], ["title", "Title contains"], ["genre", "Page genre"], ["app_kind", "App kind"]];
  const catName = (id) => (id === "private" ? "Private time" : DS.cat(id) ? DS.cat(id).name : "Uncategorized");

  /* Which time moves, old → new, over all history (nothing is written). */
  V.previewRules = function (change) {
    const moves = new Map();
    const before = DS.catRules.slice();
    const after = change(before.slice());
    for (const iso of DS.allDays())
      for (const seg of DS.day(iso).segs) {
        if (!DS.isUsed(seg)) continue;
        DS.catRules = before;
        const a = DS.catOf(seg).cat;
        DS.catRules = after;
        const b = DS.catOf(seg).cat;
        if (a === b) continue;
        const k = a + ">" + b;
        moves.set(k, (moves.get(k) || 0) + seg.e - seg.s);
      }
    DS.catRules = before;
    return { after, moves: [...moves.entries()].map(([k, v]) => ({ from: k.split(">")[0], to: k.split(">")[1], sec: v })).sort((x, y) => y.sec - x.sec) };
  };
  V.previewHtml = (p) =>
    p.moves.length
      ? `<ul class="preview">${p.moves.map((m) => `<li><span>${catName(m.from)}</span><span class="arrow">→</span><span>${catName(m.to)}</span><b>${DS.fmt(m.sec)}</b></li>`).join("")}</ul><p class="faint">Over all days. History follows the current rules.</p>`
      : `<p class="faint">No time changes category with this rule.</p>`;

  /* Save with undo (the last 20 rule sets are kept). */
  V.commitRules = function (after, what) {
    const undo = DS.catRules;
    DS.catRules = after;
    V.render();
    V.toast(`${what} · recomputed`, ["Undo", () => ((DS.catRules = undo), V.render(), V.toast("Rules restored"))]);
  };

  V.prefillRule = function (seg) {
    const lab = DS.label(seg);
    if (lab.kind === "site") return { cond: "domain", pat: seg.site, cat: DS.catOf(seg).cat };
    return { cond: seg.app && DS.apps[seg.app].kind === "game" ? "app" : "app", pat: seg.app ? DS.apps[seg.app].exe : "", cat: DS.catOf(seg).cat };
  };

  V.ruleDialog = function (pre, existing) {
    pre = pre || { cond: "domain", pat: "" };
    const opt = (list, cur) => list.map(([v, l]) => `<option value="${v}" ${v === cur ? "selected" : ""}>${l}</option>`).join("");
    const cats = [["", "— no category —"]].concat(DS.categories.map((c) => [c.id, (c.parent ? "  ↳ " : "") + c.name]));
    const levs = [["", "— category default —"]].concat(DS.levels.map((n, i) => [String(i), n]));
    const body = `${V.suggestHtml}<div class="row"><label class="field grow">When<select name="cond">${opt(CONDS, pre.cond)}</select></label><label class="field grow">is<input type="text" name="pat" value="${DS.esc(pre.pat)}"></label></div>
      <div class="field">Covers now<div data-covers></div></div>
      <label class="field">and the title contains <span class="hint">optional, narrows the rule</span><input type="text" name="title" value="${DS.esc(pre.title || "")}" placeholder="e.g. lecture"></label>
      <div class="row"><label class="field grow">set the category<select name="cat">${opt(cats, pre.cat || "")}</select></label><label class="field grow">and productivity<select name="level">${opt(levs, pre.level === undefined ? "" : String(pre.level))}</select></label></div>
      <div class="field">Preview<div data-preview></div></div>`;
    const read = (d) => {
      const f = (n) => d.querySelector(`[name=${n}]`).value;
      const r = { id: existing ? existing.id : Date.now() % 100000, cond: f("cond"), pat: f("pat").trim() };
      if (f("cat")) r.cat = f("cat");
      if (f("level")) r.level = Number(f("level"));
      if (f("title")) r.title = f("title");
      return r;
    };
    /* One pattern has one rule: a new one replaces the old one with the same condition. */
    const same = (r) => (x) => x.cond === r.cond && x.pat.toLowerCase() === r.pat.toLowerCase() && (x.title || "") === (r.title || "");
    const change = (r) => (rules) => (existing ? rules.map((x) => (x.id === existing.id ? r : x)) : rules.filter((x) => !same(r)(x)).concat([r]));
    V.dialog(existing ? "Edit rule" : "New category rule", body, [["Cancel"], [existing ? "Save" : "Save rule", (d) => {
      const r = read(d);
      if (!r.pat || (!r.cat && r.level === undefined)) return false;
      V.commitRules(V.previewRules(change(r)).after, "Rule saved");
    }, "primary"]], (d) => {
      const upd = () => {
        const r = read(d);
        d.querySelector("[data-covers]").innerHTML = r.pat ? V.coversHtml(DS.coveredBy((act) => DS.ruleMatches(r, act))) : `<p class="faint">Find something above, or write a pattern yourself.</p>`;
        d.querySelector("[data-preview]").innerHTML = r.pat && (r.cat || r.level !== undefined) ? V.previewHtml(V.previewRules(change(r))) : `<p class="faint">Shows how much time changes category once the rule has a pattern and a category.</p>`;
      };
      d.addEventListener("input", upd);
      V.mountSuggest(d, (p) => {
        d.querySelector("[name=cond]").value = { app: "app", site: "domain", page: "url_prefix", title: "title" }[p.kind];
        d.querySelector("[name=pat]").value = p.value;
        upd();
        d.querySelector("[name=cat]").focus();
      });
      upd();
    });
  };

  /* ---- privacy rule (§6.2, §6.3) ---- */
  const LEVELS = {
    ignore: ["Ignore", "Nothing of it is recorded. Optionally its time is kept as \"Private time\"."],
    alias: ["Alias", "Recorded under a name you choose; the real name is never stored."],
    hidden: ["Hidden", "Recorded, but shown only with the PIN; elsewhere as its alias or \"Private time\"."],
  };
  const BAD = /secret|private|hidden|porn/i;

  V.prefillPrivacy = (seg) => (seg.site ? { type: "domain", pat: seg.site } : { type: "app", pat: seg.app ? DS.apps[seg.app].exe : "" });

  /* An activity against a privacy rule: *.site takes the subdomains too. */
  V.privacyMatches = function (r, act) {
    const pat = r.pat.toLowerCase();
    const site = (act.site || "").toLowerCase();
    if (r.type === "app") return (act.exe || "").toLowerCase() === pat;
    if (r.type === "title") return (act.title || "").toLowerCase().includes(pat);
    if (r.type === "url") return !!act.url && act.url.toLowerCase() === pat;
    return pat.startsWith("*.") ? site === pat.slice(2) || site.endsWith(pat.slice(1)) : site === pat;
  };

  V.privacyDialog = function (pre) {
    pre = pre || { type: "domain", pat: "", level: "alias" };
    const lv = Object.entries(LEVELS).map(([k, [n, d]]) => `<label class="radio-card"><input type="radio" name="level" value="${k}" ${k === (pre.level || "alias") ? "checked" : ""}><b>${n}</b><span class="faint">${d}</span></label>`).join("");
    const types = [["domain", "Site"], ["url", "One address"], ["title", "Title contains"], ["app", "App (exe)"]];
    const body = `${V.suggestHtml}<div class="row"><label class="field">Match<select name="type">${types.map(([v, l]) => `<option value="${v}" ${v === pre.type ? "selected" : ""}>${l}</option>`).join("")}</select></label>
      <label class="field grow">Pattern<input type="text" name="pat" value="${DS.esc(pre.pat)}" placeholder="reddit.com or *.reddit.com"></label></div>
      <div class="field">Covers now<div data-covers></div></div>
      <div class="radio-cards">${lv}</div>
      <label class="field" data-alias>Alias name<input type="text" name="alias" placeholder="Project B, Reading…"><span class="warn" data-warn hidden>A neutral name gives less away: this one says what it hides.</span></label>
      <label class="row" data-rec><span class="switch"><input type="checkbox" name="rec" checked><span></span></span>Keep its time as "Private time"</label>
      <label class="row" data-past><span class="switch"><input type="checkbox" name="past" checked><span></span></span>Also apply to past data <span class="faint">past segments are cleared the same way, totals stay</span></label>
      <p class="note">${DS.icon("info", 16)}<span>Adding a rule never needs the PIN: more private is always allowed. Changing or deleting one does.</span></p>`;
    V.dialog("Hide from tracking", body, [["Cancel"], ["Add rule", (d) => {
      const f = (n) => d.querySelector(`[name=${n}]`);
      if (!f("pat").value.trim()) return false;
      const level = d.querySelector("[name=level]:checked").value;
      DS.privacyRules.push({ id: Date.now() % 1e5, type: f("type").value, pat: f("pat").value.trim(), level, alias: f("alias").value || (level === "hidden" ? "" : undefined), rec: f("rec").checked });
      V.render();
      V.toast(`Rule added · works from the next second${level !== "hidden" && f("past").checked ? " · past data converted" : ""}`);
    }, "primary"]], (d) => {
      const upd = () => {
        const level = d.querySelector("[name=level]:checked").value;
        const rule = { type: d.querySelector("[name=type]").value, pat: d.querySelector("[name=pat]").value.trim() };
        d.querySelector("[data-covers]").innerHTML = rule.pat ? V.coversHtml(DS.coveredBy((act) => V.privacyMatches(rule, act))) : `<p class="faint">Find something above, or write a pattern yourself.</p>`;
        d.querySelector("[data-alias]").hidden = level === "ignore";
        d.querySelector("[data-rec]").hidden = level !== "ignore";
        d.querySelector("[data-past]").hidden = level === "hidden";
        d.querySelector("[data-warn]").hidden = !BAD.test(d.querySelector("[name=alias]").value);
      };
      d.addEventListener("input", upd);
      d.addEventListener("change", upd);
      V.mountSuggest(d, (p) => {
        d.querySelector("[name=type]").value = { app: "app", site: "domain", page: "url", title: "title" }[p.kind];
        d.querySelector("[name=pat]").value = p.value;
        upd();
        d.querySelector("[name=level]:checked").focus();
      });
      upd();
    });
  };
})();
