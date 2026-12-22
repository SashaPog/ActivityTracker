/* Direction A, Map: area is time; a click goes one level deeper. */
(function () {
  const DS = window.DS;
  const D = window.DIR;
  let path = [];

  /* Squarified treemap: rows are added while the tiles get less stretched. */
  function layout(items, box) {
    const total = items.reduce((s, i) => s + i.used, 0);
    const scale = (box.w * box.h) / total;
    const out = [];
    let { x, y, w, h } = box;
    let row = [];
    const worst = (r, side) => {
      const sum = r.reduce((s, i) => s + i.used * scale, 0);
      return Math.max(...r.map((i) => Math.max((side * side * i.used * scale) / (sum * sum), (sum * sum) / (side * side * i.used * scale))));
    };
    const flush = () => {
      const sum = row.reduce((s, i) => s + i.used * scale, 0);
      const wide = w >= h;
      const depth = sum / (wide ? h : w);
      let at = wide ? y : x;
      row.forEach((item) => {
        const len = (item.used * scale) / depth;
        out.push(wide ? { item, x, y: at, w: depth, h: len } : { item, x: at, y, w: len, h: depth });
        at += len;
      });
      if (wide) (x += depth), (w -= depth);
      else (y += depth), (h -= depth);
      row = [];
    };
    for (const item of items) {
      const side = Math.min(w, h);
      if (row.length && worst([...row, item], side) > worst(row, side)) flush();
      row.push(item);
    }
    if (row.length) flush();
    return out;
  }

  const place = (r) => `left:${r.x}px;top:${r.y}px;width:${Math.max(0, r.w - 4)}px;height:${Math.max(0, r.h - 4)}px`;
  function tile(r, cls, go) {
    const size = Math.max(12, Math.min(38, Math.sqrt(r.w * r.h) / 8));
    const text = r.w > 54 && r.h > 26 ? `<b style="font-size:${size}px">${DS.esc(r.item.name || r.item.title)}</b>${r.h > 52 ? `<span>${DS.fmt(r.item.used)}</span>` : ""}` : "";
    const name = `${r.item.name || r.item.title}, ${DS.fmt(r.item.used)}`;
    return `<button class="tile ${cls}" style="${place(r)}" title="${DS.esc(name)}" aria-label="${DS.esc(name)}" data-go="${go === null ? "" : DS.esc(go)}">${text}</button>`;
  }

  function tiles(tops, box) {
    if (!path.length)
      return layout(tops, box).map((r) => layout(r.item.items, { x: r.x, y: r.y, w: r.w - 6, h: r.h - 6 }).map((q) => tile(q, `c-${r.item.id}`, r.item.id)).join("")).join("");
    const top = tops.find((t) => t.id === path[0]);
    if (path.length === 1) return layout(top.items, box).map((r) => tile(r, `c-${top.id}`, r.item.pages && r.item.pages.length ? r.item.key : null)).join("");
    return layout(top.items.find((i) => i.key === path[1]).pages, box).map((r) => tile(r, `c-${top.id}`, null)).join("");
  }
  function crumbs(tops, total) {
    const parts = [`<button data-up="0">Saturday, Dec 19</button>`];
    const top = tops.find((t) => t.id === path[0]);
    if (top) parts.push(`<button data-up="1">${top.name}</button>`);
    const item = top && top.items.find((i) => i.key === path[1]);
    if (item) parts.push(`<button data-up="2">${DS.esc(item.name)}</button>`);
    return `${parts.join("<i>/</i>")}<strong>${DS.fmt((item || top || { used: total }).used)}</strong>`;
  }
  function strip() {
    const [from, to] = DS.activeSpan([D.iso]);
    const bars = D.runs(D.iso, 0).filter((r) => r.id !== "away").map((r) => `<i class="c-${r.id} ${path[0] && path[0] !== r.id ? "dim" : ""}" style="left:${((r.s - from) / (to - from)) * 100}%;width:${((r.e - r.s) / (to - from)) * 100}%" title="${D.catName(r.id)}, ${DS.hhmm(r.s)} to ${DS.hhmm(r.e)}"></i>`).join("");
    return `<div class="when"><span>${DS.hhmm(from)}</span><div>${bars}</div><span>${DS.hhmm(to)}</span></div>`;
  }

  D.looks.map = {
    title: "Карта",
    idea: "Площа плитки це час. Весь екран показує, куди він пішов, а меню заховане в шляху вгорі.",
    tryIt: "клікніть на синю плитку, потім на github.com; назад ведуть слова вгорі.",
    weak: "видно «скільки», а «коли» лише на смузі внизу.",
    draw(root) {
      const tops = D.tops([D.iso]);
      const total = tops.reduce((s, t) => s + t.used, 0);
      root.innerHTML = `<div class="bar"><div class="crumbs">${crumbs(tops, total)}</div><nav>${D.nav(["Day", "Week", "Month", "Rules", "Settings"], "Day")}</nav></div><div class="area"></div>${strip()}`;
      const area = root.querySelector(".area");
      area.innerHTML = tiles(tops, { x: 0, y: 0, w: area.clientWidth, h: area.clientHeight });
      root.onclick = (e) => {
        const up = e.target.closest("[data-up]");
        const go = e.target.closest("[data-go]");
        if (up) path = path.slice(0, Number(up.dataset.up));
        else if (go && go.dataset.go) path = path.concat(go.dataset.go);
        else return;
        this.draw(root);
      };
    },
  };
})();
