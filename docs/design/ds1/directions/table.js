/* Direction C, Worktable: one search line and one table for everything. */
(function () {
  const DS = window.DS;
  const D = window.DIR;
  const st = { q: "", by: "category", at: 0 };
  const KIND = { site: "Sites", app: "Apps", game: "Games", browser: "Browsers", alias: "Aliases", private: "Private time" };
  const days = () => DS.rangeDays("week", DS.todayIso).filter((d) => d <= DS.todayIso);

  function rows() {
    const perDay = days().map((iso) => D.tops([iso]));
    const all = D.tops(days()).flatMap((t) => t.items.map((i) => ({ ...i, top: t.id })));
    all.forEach((r) => (r.week = perDay.map((tops) => tops.flatMap((t) => (t.id === r.top ? t.items : [])).filter((i) => i.key === r.key).reduce((s, i) => s + i.used, 0))));
    const q = st.q.toLowerCase();
    return all.filter((r) => !q || [r.name, D.catName(r.top), ...r.pages.map((p) => p.title)].some((s) => s.toLowerCase().includes(q))).sort((a, b) => b.used - a.used);
  }
  function groups(list) {
    const key = { category: (r) => D.catName(r.top), type: (r) => KIND[r.kind], nothing: () => "Everything" }[st.by];
    const m = new Map();
    list.forEach((r) => m.set(key(r), (m.get(key(r)) || []).concat(r)));
    return [...m.entries()].map(([name, items]) => ({ name, items, used: items.reduce((s, i) => s + i.used, 0) })).sort((a, b) => b.used - a.used);
  }
  const cell = (s, max) => `<td class="n"><i style="opacity:${s ? 0.12 + (s / max) * 0.5 : 0}"></i><span>${s ? DS.fmt(s) : ""}</span></td>`;
  function body(list, total) {
    const max = Math.max(1, ...list.flatMap((r) => r.week));
    let n = -1;
    return groups(list)
      .map((g) => {
        const inner = g.items.map((r) => (n++, `<tr class="${n === st.at ? "at" : ""}" data-n="${n}"><td>${DS.esc(r.name)}</td><td><i class="dot b-${r.top}"></i>${D.catName(r.cat || "none")}</td>${r.week.map((s) => cell(s, max)).join("")}<td class="n">${DS.fmt(r.used)}</td><td class="n">${DS.pct(r.used, total)} %</td></tr>`)).join("");
        return `<tbody><tr class="group"><th scope="rowgroup" colspan="${days().length + 2}">${g.name}</th><th class="n">${DS.fmt(g.used)}</th><th class="n">${DS.pct(g.used, total)} %</th></tr>${inner}</tbody>`;
      })
      .join("");
  }
  function detail(r) {
    if (!r) return `<p>Nothing matches. Clear the search with Esc.</p>`;
    const pages = r.pages.length ? `<h3>Pages</h3><ul>${r.pages.slice(0, 6).map((p) => `<li><span>${DS.esc(p.title || "No title")}</span><b>${DS.fmt(p.used)}</b></li>`).join("")}</ul>` : "";
    return `<h2>${DS.esc(r.name)}</h2><p>${DS.fmt(r.used)} this week in ${D.catName(r.cat || "none")}</p><div class="acts"><button><kbd>C</kbd> Change category</button><button><kbd>H</kbd> Hide</button><button><kbd>T</kbd> Show on the timeline</button></div>${pages}`;
  }
  function fill(root) {
    const list = rows();
    const total = list.reduce((s, r) => s + r.used, 0);
    const flat = groups(list).flatMap((g) => g.items);
    st.at = Math.max(0, Math.min(st.at, flat.length - 1));
    root.querySelector("table").innerHTML = `<thead><tr><th>Name</th><th>Category</th>${days().map((d) => `<th class="n">${DS.DAYS[DS.weekday(d)]}</th>`).join("")}<th class="n">Total</th><th class="n">Share</th></tr></thead>${body(list, total)}`;
    root.querySelector("aside").innerHTML = detail(flat[st.at]);
    root.querySelectorAll("[data-by]").forEach((b) => b.setAttribute("aria-pressed", b.dataset.by === st.by));
  }

  D.looks.table = {
    title: "Робоча таблиця",
    idea: "Усе в одній таблиці з пошуком: дні стовпцями, темніша клітинка означає більше часу. Дії мають клавіші.",
    tryIt: "напишіть «git» або «work», ходіть стрілками вгору і вниз, змініть групування.",
    weak: "найточніша, але найменш наочна.",
    draw(root) {
      root.innerHTML = `<div class="cmd"><input type="search" value="${DS.esc(st.q)}" placeholder="Search apps, sites, pages and categories" aria-label="Search"><div class="by">Group by ${["category", "type", "nothing"].map((b) => `<button data-by="${b}">${b}</button>`).join("")}</div><nav>${D.nav(["This week", "Rules", "Privacy", "Settings"], "This week")}</nav></div><div class="split"><div class="scroll"><table></table></div><aside></aside></div>`;
      const input = root.querySelector("input");
      fill(root);
      input.focus({ preventScroll: true });
      input.oninput = () => ((st.q = input.value.trim()), (st.at = 0), fill(root));
      root.onkeydown = (e) => {
        if (e.key === "Escape") return (input.value = st.q = ""), fill(root);
        if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
        e.preventDefault();
        st.at += e.key === "ArrowDown" ? 1 : -1;
        fill(root);
        const row = root.querySelector("tr.at");
        if (row) row.scrollIntoView({ block: "nearest" });
      };
      root.onclick = (e) => {
        const by = e.target.closest("[data-by]");
        const row = e.target.closest("[data-n]");
        if (by) (st.by = by.dataset.by), (st.at = 0);
        else if (row) st.at = Number(row.dataset.n);
        else return;
        fill(root);
      };
    },
  };
})();
