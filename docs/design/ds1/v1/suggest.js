/* Version 1 "Classic": "Find it in your history", the search on top of both
   rule dialogs. A pick fills in the kind of rule and its pattern. */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const MAX = 8;
  const NAMED = /^[^\s]+\.[a-z]{2,}(\/\S*)?$/i; // an address or a file name

  const catChip = (r) => {
    if (!V.S.catsOn) return "";
    const c = DS.cat(r.cat);
    return `<span class="chip">${c ? `<i class="sw" style="background:var(${c.color})"></i>${DS.esc(c.name)}` : "No category yet"}</span>`;
  };
  const pick = (kind, value, inner, cls) => `<button type="button" class="sg-pick ${cls || ""}" data-pick="${kind}" data-value="${DS.esc(value)}">${inner}</button>`;

  function pageRows(pages) {
    return pages.slice(0, 5).map((p) => `<li>${pick("page", p.url, `<span class="sg-name">${DS.esc(p.title || "No title")}<small class="mono">${DS.esc(p.url)}</small></span><span class="faint">${DS.fmt(p.used)}</span>`, "page")}</li>`).join("");
  }
  function row(r, open) {
    const site = r.kind === "site";
    const pages = r.own ? r.pages : r.hit;
    const small = site ? "" : `<small class="mono">${DS.esc(r.exe)}</small>`;
    const main = pick(site ? "site" : "app", site ? r.name : r.exe, `${V.tile(r)}<span class="sg-name">${DS.esc(r.name)}${small}</span>${catChip(r)}<span class="faint">${DS.fmt(r.used)}</span>`);
    const shown = open.has(r.key) || !r.own;
    const more = site && pages.length ? `<button type="button" class="sg-more" data-pages="${DS.esc(r.key)}" aria-expanded="${shown}">${shown ? "Hide pages" : "Pages"}</button>` : "";
    return `<li><div class="sg-row">${main}${more}</div>${shown && pages.length ? `<ul>${pageRows(pages)}</ul>` : ""}</li>`;
  }

  /* What was typed, used as it is: for things not in the history yet. */
  function typed(q, rows) {
    const known = rows.some((r) => r.name === q || (r.exe || "").toLowerCase() === q.toLowerCase());
    const text = pick("title", q, `<span class="sg-name">Every window or page with “${DS.esc(q)}” in its title</span>`);
    if (known || !NAMED.test(q)) return text;
    const clean = q.replace(/^https?:\/\//i, "").replace(/^www\./i, "").replace(/\/$/, "");
    const [kind, word] = /\.exe$/i.test(clean) ? ["app", "app"] : clean.includes("/") ? ["page", "address"] : ["site", "site"];
    return pick(kind, clean, `<span class="sg-name">Use the ${word} <b class="mono">${DS.esc(clean)}</b><small>not in your history yet; the rule works from the first visit</small></span>`) + text;
  }

  function results(list, q, open) {
    if (!q) return "";
    const { rows, more } = DS.findRecorded(list, q, MAX);
    const group = (name, of) => (of.length ? `<h3>${name}</h3><ul>${of.map((r) => row(r, open)).join("")}</ul>` : "");
    const none = rows.length || NAMED.test(q) ? "" : `<p class="faint">Nothing you used matches. Type a full address (coursera.org) or file name (app.exe) to use it anyway.</p>`;
    const rest = more ? `<p class="faint">${more} more, type a little more to narrow it down.</p>` : "";
    return `${group("Apps", rows.filter((r) => r.kind !== "site"))}${group("Sites", rows.filter((r) => r.kind === "site"))}${none}${rest}<h3>As typed</h3>${typed(q, rows)}`;
  }

  V.suggestHtml = `<div class="field"><label for="sg-q">Find an app, a site or a page</label>
    <input type="search" id="sg-q" autocomplete="off" placeholder="Start typing, e.g. tel or you"><div class="sg" data-sg hidden></div>
    <span class="hint">Searches only what was recorded on this PC. A pick fills in the rule below.</span></div>`;

  function arrowKeys(box, input, e) {
    if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
    const all = [input, ...box.querySelectorAll(".sg-pick")];
    const at = all.indexOf(document.activeElement);
    const next = all[at + (e.key === "ArrowDown" ? 1 : -1)];
    if (at < 0 || !next) return;
    e.preventDefault();
    next.focus();
  }

  /* onPick({kind: app | site | page | title, value}) */
  V.mountSuggest = function (dialog, onPick) {
    const input = dialog.querySelector("#sg-q");
    const box = dialog.querySelector("[data-sg]");
    const list = DS.recorded();
    const open = new Set();
    const draw = () => {
      box.innerHTML = results(list, input.value.trim(), open);
      box.hidden = !box.innerHTML;
    };
    input.addEventListener("input", (e) => (e.stopPropagation(), draw()));
    input.parentElement.addEventListener("keydown", (e) => {
      if (e.key === "Enter" && e.target === input && !box.hidden) e.preventDefault(), box.querySelector(".sg-pick").click();
      arrowKeys(box, input, e);
    });
    box.addEventListener("click", (e) => {
      const pages = e.target.closest("[data-pages]");
      if (pages) {
        const key = pages.dataset.pages;
        open.has(key) ? open.delete(key) : open.add(key);
        draw();
        return [...box.querySelectorAll("[data-pages]")].find((b) => b.dataset.pages === key)?.focus();
      }
      const p = e.target.closest("[data-pick]");
      if (!p) return;
      input.value = "";
      draw();
      onPick({ kind: p.dataset.pick, value: p.dataset.value });
    });
  };

  /* "Covers now": what the pattern matches in the history. */
  V.coversHtml = function (rows) {
    if (!rows.length) return `<p class="faint">Nothing recorded matches yet. The rule will work when something does.</p>`;
    const names = rows.slice(0, 5).map((r) => `<span class="chip">${DS.esc(r.name)} · ${DS.fmt(r.used)}</span>`).join(" ");
    return `<div class="covers">${names}${rows.length > 5 ? ` <span class="faint">and ${rows.length - 5} more</span>` : ""}</div>`;
  };
})();
