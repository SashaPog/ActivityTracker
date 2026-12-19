/* Version 1 "Classic": the privacy screen (§9.6) with the PIN (§6.5). */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;
  S.incognito = S.incognito || "time_only";
  const LV = { ignore: "Ignore", alias: "Alias", hidden: "Hidden" };
  const TYPE = { domain: "Site", url: "Address", title: "Title", app: "App" };
  const locked = () => S.pinSet && !DS.view.unlocked;

  function testBox() {
    return `<div class="row"><input type="search" class="grow" data-ptest placeholder="Test: type an address, a window title or an app (reddit.com/r/rust, Obsidian.exe)"></div><div class="test-out" data-ptest-out></div>`;
  }
  function matchRule(r, q) {
    const host = q.split("/")[0].toLowerCase();
    if (r.type === "app") return q.toLowerCase() === r.pat.toLowerCase();
    if (r.type === "title") return q.toLowerCase().includes(r.pat.toLowerCase());
    if (r.type === "url") return q === r.pat;
    return r.pat.startsWith("*.") ? host === r.pat.slice(2) || host.endsWith(r.pat.slice(1)) : host === r.pat;
  }
  function testOut(q) {
    if (!q) return "";
    const rank = { url: 0, domain: 1, title: 2, app: 3 };
    const prio = { ignore: 0, alias: 1, hidden: 2 };
    const hits = DS.privacyRules.filter((r) => matchRule(r, q)).sort((a, b) => rank[a.type] - rank[b.type] || (a.type === "domain" ? b.pat.length - a.pat.length : 0) || prio[a.level] - prio[b.level]);
    if (!hits.length) return `<div class="test-win">No rule matches: recorded as usual.</div>`;
    const [w, ...rest] = hits;
    return `<div class="test-win">Wins: <span class="chip ${w.level}">${LV[w.level]}</span> ${TYPE[w.type]} <span class="mono">${DS.esc(w.pat)}</span>${w.alias ? ` → “${DS.esc(w.alias)}”` : ""}</div>${rest.length ? `<div class="faint">Also matches: ${rest.map((r) => `${LV[r.level]} <span class="mono">${DS.esc(r.pat)}</span>`).join(", ")}</div>` : ""}`;
  }

  function rulesCard() {
    const rows = DS.privacyRules
      .filter((r) => !(r.type === "app" && r.level === "ignore"))
      .map((r) => `<tr><td>${TYPE[r.type]}</td><td class="mono">${DS.esc(r.pat)}</td><td><span class="chip ${r.level}">${LV[r.level]}</span></td><td>${r.alias ? DS.esc(r.alias) : '<span class="faint">—</span>'}</td>
        <td>${r.level === "ignore" ? (r.rec ? "as Private time" : "nothing") : '<span class="faint">—</span>'}</td><td class="nowrap"><button class="btn icon-btn" aria-label="Edit">${DS.icon("edit", 15)}</button><button class="btn icon-btn" data-act="prule-del" data-id="${r.id}" aria-label="Delete">${DS.icon("trash", 15)}</button></td></tr>`)
      .join("");
    return `<section class="card"><div class="card-head"><h2 class="card-title">Rules</h2><span class="faint">most specific wins: address › site › title › app; then Ignore › Alias › Hidden</span><span class="grow"></span><button class="btn primary" data-act="prule-new">${DS.icon("plus", 16)}Add rule</button></div>
      ${testBox()}<table class="table"><thead><tr><th>Match</th><th>Pattern</th><th>Level</th><th>Shown as</th><th>Time kept</th><th></th></tr></thead><tbody>${rows}</tbody></table></section>`;
  }

  function aliasesCard() {
    const tot = DS.totals(DS.rangeDays("week", DS.todayIso));
    const used = new Map(tot.browser.concat(tot.apps).filter((r) => r.kind === "alias").map((r) => [r.name, r.used]));
    const opts = (cur) => `<option value="">Uncategorized</option>` + DS.categories.map((c) => `<option value="${c.id}" ${c.id === cur ? "selected" : ""}>${c.name}</option>`).join("");
    const rows = DS.aliases.map((a) => `<tr><td><b>${DS.esc(a.name)}</b></td><td>${S.catsOn ? `<select aria-label="Category of ${DS.esc(a.name)}">${opts(a.cat)}</select>` : '<span class="faint">categories off</span>'}</td><td class="muted">${DS.fmt(used.get(a.name) || 0)} this week</td></tr>`).join("");
    return `<section class="card"><div class="card-head"><h2 class="card-title">Aliases</h2></div><table class="table"><tbody>${rows}</tbody></table></section>`;
  }

  function neverCard() {
    const apps = DS.privacyRules.filter((r) => r.type === "app" && r.level === "ignore");
    return `<section class="card"><div class="card-head"><h2 class="card-title">Apps never recorded</h2><span class="grow"></span><button class="btn" data-act="never-add">${DS.icon("plus", 16)}Add app</button></div>
      <ul class="plain">${apps.map((r) => `<li class="row"><span class="tile grey">${DS.esc(r.pat[0])}</span><span class="mono grow">${DS.esc(r.pat)}</span><span class="faint">${r.rec ? "time kept as Private time" : "no trace"}</span></li>`).join("")}</ul></section>`;
  }

  function incognitoCard() {
    const opt = (v, l, d) => `<label class="radio-card"><input type="radio" name="incog" value="${v}" ${S.incognito === v ? "checked" : ""} data-act="incog"><b>${l}</b><span class="faint">${d}</span></label>`;
    const per = DS.browsers.filter((b) => b.state === "Connected" || b.reg).map((b) => `<span class="chip">${b.name}: Allow in Incognito ${b.incognito ? "on" : "off"}</span>`).join(" ");
    return `<section class="card"><div class="card-head"><h2 class="card-title">Incognito windows</h2></div><div class="radio-cards two">${opt("time_only", "Time only", "Counted as \"Private browsing\", no site, title or address.")}${opt("not_tracked", "Not tracked", "Nothing is recorded; the time is a gap.")}</div><div class="row" style="margin-top:12px">${per}</div></section>`;
  }

  function pinCard() {
    const body = S.pinSet
      ? `<div class="row"><button class="btn" data-act="pin-change">Change PIN</button><button class="btn" data-act="pin-remove">Remove PIN</button><button class="link-btn" data-act="pin-reset">Forgot it? Reset…</button></div>
         <label class="row set-row"><span class="grow"><b>Detailed mode needs the PIN</b><br><span class="faint">Window titles and pages stay behind the PIN</span></span><span class="switch"><input type="checkbox" data-act="pin-detailed" ${S.detailedPin ? "checked" : ""}><span></span></span></label>`
      : `<p class="muted">No PIN: anyone at this PC can open these rules and see Hidden time.</p><button class="btn primary" data-act="pin-set">Set a PIN</button>`;
    return `<section class="card"><div class="card-head"><h2 class="card-title">${DS.icon("privacy")}PIN</h2></div>${body}</section>`;
  }

  function threat() {
    return `<details class="card threat"><summary class="card-title">${DS.icon("shield")}What this protects, and what not</summary>
      <p>It protects against someone browsing this dashboard on this PC while a PIN is set.</p>
      <p>It does <b>not</b> protect against someone with a copy of the database file (rules and Hidden data are readable there), against malware, or against an admin using your Windows account.</p>
      <p class="faint">Alias and Ignore never store the real name, so even a copy shows only the alias or "Private time". Nothing ever leaves this PC.</p></details>`;
  }

  function privateMode() {
    return `<section class="card pm"><div><h2 class="card-title">Private mode</h2><p class="sub">Everything from now on is recorded as "Private time" only, also music in the background.</p></div>
      <span class="switch"><input type="checkbox" data-act="pm" ${S.privateMode ? "checked" : ""} aria-label="Private mode"><span></span></span></section>`;
  }

  function render() {
    const status = !S.pinSet ? "" : locked() ? `<button class="btn primary" data-act="unlock">${DS.icon("privacy", 16)}Unlock</button>` : `<span class="chip">Unlocked · locks after 5 min idle</span><button class="btn" data-act="lock">Lock now</button>`;
    const head = `<header class="topbar"><div><h1 class="title">Privacy</h1><div class="subtitle">Rules apply before anything is stored</div></div><div class="controls">${status}</div></header>`;
    if (locked())
      return `${head}<section class="card locked"><span class="lock-ico">${DS.icon("privacy", 28)}</span><div><h2 class="card-title">The rules are hidden</h2><p class="muted">Enter the PIN to see or change them. Adding a new rule never needs it: more private is always allowed.</p></div>
        <div class="row"><button class="btn primary" data-act="unlock">Enter PIN</button><button class="btn" data-act="prule-new">${DS.icon("plus", 16)}Add a rule</button></div></section>${privateMode()}${threat()}`;
    const noPin = S.pinSet ? "" : `<p class="note warn">${DS.icon("info", 16)}<span>No PIN is set, so these rules and Hidden time are open to anyone at this PC. <button class="link-btn" data-act="pin-set">Set a PIN</button></span></p>`;
    return `${head}${noPin}${privateMode()}${rulesCard()}<div class="grid g2">${aliasesCard()}${neverCard()}</div><div class="grid g2">${incognitoCard()}${pinCard()}</div>${threat()}`;
  }

  function mount(root) {
    const t = root.querySelector("[data-ptest]");
    if (t) t.addEventListener("input", () => (root.querySelector("[data-ptest-out]").innerHTML = testOut(t.value.trim())));
  }

  const pinDialog = (title, then) =>
    V.dialog(title, `<label class="field">New PIN<input type="password" inputmode="numeric" maxlength="8" placeholder="4–8 digits"></label><label class="field">Again<input type="password" inputmode="numeric" maxlength="8"></label><p class="faint">There is no recovery by email: nothing leaves this PC. A forgotten PIN can only be reset, which removes all rules.</p>`, [["Cancel"], ["Save", (d) => {
      const [a, b] = [...d.querySelectorAll("input")].map((i) => i.value);
      if (!/^\d{4,8}$/.test(a) || a !== b) return false;
      then();
    }, "primary"]]);

  Object.assign(V.actions, {
    unlock: () => V.askPin("The privacy rules are behind your PIN.", V.render),
    lock() {
      DS.view.unlocked = false;
      V.render();
    },
    "prule-new": () => V.privacyDialog(),
    "prule-del"(el) {
      V.askPin("Deleting a rule loosens privacy.", () => {
        const r = DS.privacyRules.find((x) => x.id === Number(el.dataset.id));
        V.dialog("Delete this rule?", `<p>From now on <span class="mono">${DS.esc(r.pat)}</span> is recorded as usual.${r.level === "hidden" ? " Its past time shows its real names again." : " Past data stays as it was stored."}</p>`, [["Cancel"], ["Delete", () => (DS.privacyRules.splice(DS.privacyRules.indexOf(r), 1), V.render()), "primary danger"]]);
      });
    },
    "never-add": () => V.privacyDialog({ type: "app", pat: "", level: "ignore" }),
    incog(el) {
      S.incognito = el.value;
    },
    pm(el) {
      if (!el.checked && S.pinSet && !DS.view.unlocked) {
        el.checked = true;
        return V.askPin("Turning private mode off early needs the PIN.", () => ((S.privateMode = false), V.render()));
      }
      S.privateMode = el.checked;
      V.render();
    },
    "pin-set": () => pinDialog("Set a PIN", () => ((S.pinSet = true), (DS.view.unlocked = true), V.render())),
    "pin-change": () => V.askPin("Changing the PIN needs the old one.", () => pinDialog("Change PIN", V.render)),
    "pin-remove": () => V.askPin("Removing the PIN needs it once more.", () => ((S.pinSet = false), V.render())),
    "pin-reset": () => V.resetPin(),
    "pin-detailed"(el) {
      S.detailedPin = el.checked;
    },
  });

  V.screens.privacy = { render, mount };
})();
