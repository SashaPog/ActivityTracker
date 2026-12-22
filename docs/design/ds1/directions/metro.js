/* Direction F, Metro: each category is a line; attention rides along it and
   changes lines when you switch. */
(function () {
  const DS = window.DS;
  const D = window.DIR;
  let picked = 0;
  const LEFT = 210;
  const TOP = 46;

  function stage(runs, tops, W, H) {
    const lanes = new Map(tops.map((t, i) => [t.id, TOP + ((H - TOP - 30) / tops.length) * (i + 0.5)]));
    const from = Math.floor(runs[0].s / 3600) * 3600;
    const to = Math.ceil(runs[runs.length - 1].e / 3600) * 3600;
    return { lanes, W, H, from, to, x: (s) => LEFT + ((s - from) / (to - from)) * (W - LEFT - 40) };
  }
  function grid(g, tops) {
    const hours = [];
    for (let h = g.from; h <= g.to; h += 7200) hours.push(`<text class="hour" x="${g.x(h)}" y="22">${DS.hhmm(h)}</text>`);
    const lanes = tops.map((t) => `<path class="lane s-${t.id}" d="M${LEFT} ${g.lanes.get(t.id)}H${g.W - 40}"/><text class="lname" x="0" y="${g.lanes.get(t.id) - 2}">${t.name}</text><text class="ltime" x="0" y="${g.lanes.get(t.id) + 17}">${DS.fmt(t.used)}</text>`);
    return hours.join("") + lanes.join("");
  }
  /* The change between two lines: a short curve, dashed over a break. */
  function link(g, a, b) {
    const [x1, y1, x2, y2] = [g.x(a.e), g.lanes.get(a.id), g.x(b.s), g.lanes.get(b.id)];
    const m = (x1 + x2) / 2;
    return `<path class="link ${b.s - a.e > 300 ? "gap" : ""}" d="M${x1} ${y1}C${m + 6} ${y1} ${m - 6} ${y2} ${x2} ${y2}"/>`;
  }
  function ride(g, r, i) {
    const y = g.lanes.get(r.id);
    const [x1, x2] = [g.x(r.s), g.x(r.e)];
    const name = `${D.catName(r.id)}, ${DS.hhmm(r.s)} to ${DS.hhmm(r.e)}`;
    const label = x2 - x1 > 84 ? `<text class="stop" x="${(x1 + x2) / 2}" y="${y - 18}">${DS.fmt(r.e - r.s)}</text>` : "";
    return `<g class="ride ${i === picked ? "on" : ""}" data-ride="${i}" tabindex="0" role="button" aria-label="${name}"><title>${name}</title><path class="hit" d="M${x1} ${y}H${x2}"/><path class="line s-${r.id}" d="M${x1} ${y}H${x2}"/><circle cx="${x1}" cy="${y}" r="6"/><circle cx="${x2}" cy="${y}" r="6"/>${label}</g>`;
  }
  function panel(r) {
    const rows = r.segs.filter(DS.isUsed).slice(0, 5).map((s) => `<li><span>${DS.hhmm(s.s)}</span><span>${DS.esc(DS.label(s).name)}</span><span>${DS.esc(DS.label(s).kind === "alias" || DS.label(s).kind === "private" ? "" : s.title)}</span><b>${DS.fmt(s.e - s.s)}</b></li>`).join("");
    return `<div><h2><i class="b-${r.id}"></i>${D.catName(r.id)}</h2><p>${DS.hhmm(r.s)} to ${DS.hhmm(r.e)}, ${DS.fmt(r.e - r.s)}</p></div><ul>${rows}</ul>`;
  }

  D.looks.metro = {
    title: "Метро",
    idea: "Кожна категорія це лінія метро, а ваша увага їде нею і пересідає на іншу. Багато пересадок видно одразу.",
    tryIt: "клікніть на відрізок лінії, унизу з'явиться, що там було.",
    weak: "для тижня і місяця потрібна спрощена схема.",
    draw(root) {
      const runs = D.runs(D.iso, 0).filter((r) => r.id !== "away");
      const tops = D.tops([D.iso]);
      const changes = runs.filter((r, i) => i && r.id !== runs[i - 1].id).length;
      root.innerHTML = `<header><h1>Saturday, Dec 19</h1><p>${DS.fmt(DS.totals([D.iso]).t.used)} used, ${changes} changes of line</p><nav>${D.nav(["Day", "Week", "Month", "Lines", "Privacy", "Settings"], "Day")}</nav></header><div class="plan"></div><footer>${panel(runs[picked])}</footer>`;
      const plan = root.querySelector(".plan");
      const g = stage(runs, tops, plan.clientWidth, plan.clientHeight);
      const links = runs.slice(1).map((r, i) => link(g, runs[i], r)).join("");
      plan.innerHTML = `<svg width="${g.W}" height="${g.H}" role="group" aria-label="The day as lines">${grid(g, tops)}${links}${runs.map((r, i) => ride(g, r, i)).join("")}</svg>`;
      const pick = (e) => {
        const r = e.target.closest("[data-ride]");
        if (!r || (e.type === "keydown" && e.key !== "Enter")) return;
        picked = Number(r.dataset.ride);
        this.draw(root);
        root.querySelector(`[data-ride="${picked}"]`).focus();
      };
      root.onclick = pick;
      root.onkeydown = pick;
    },
  };
})();
