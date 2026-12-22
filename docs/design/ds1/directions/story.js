/* Direction D, Story: the day told in sentences; every name can be opened. */
(function () {
  const DS = window.DS;
  const D = window.DIR;
  let open = null;
  const PART = [[12, "Morning"], [18, "Afternoon"], [30, "Evening"]];
  const partOf = (s) => PART.find(([h]) => s / 3600 < h)[1];
  const VERB = { work: "worked", games: "played", ent: "watched and browsed", comm: "talked", learn: "read", system: "tidied up", none: "spent time", private: "had private time" };

  function sentence(r, i, live) {
    const top = D.inside(r.segs.filter(DS.isUsed)).slice(0, 2);
    const time = `<button class="t u-${r.id}" data-open="${i}" aria-expanded="${open === i}">${DS.fmt(r.e - r.s)}</button>`;
    if (r.id === "away") return `Away for ${DS.fmt(r.e - r.s)}.`;
    if (r.id === "private") return `${time} of private time.`;
    const where = `, ${r.id === "none" ? "in" : "mostly in"} ${top.map((t) => DS.esc(t.name)).join(" and ")}`;
    return live ? `Since ${DS.hhmm(r.s)} you have ${VERB[r.id] === "read" ? "read" : VERB[r.id]} for ${time}${where}. This is still going on.` : `You ${VERB[r.id]} for ${time}${where}.`;
  }
  function details(r) {
    return `<ul class="more">${r.segs.filter(DS.isUsed).map((s) => `<li><span>${DS.hhmm(s.s)}</span><span>${DS.esc(DS.label(s).name)}<small>${DS.esc(DS.label(s).kind === "alias" ? "" : s.title)}</small></span><b>${DS.fmt(s.e - s.s)}</b></li>`).join("")}</ul>`;
  }
  function intro(t, runs) {
    const top = D.tops([D.iso]);
    const best = DS.focusSessions(D.iso).reduce((a, b) => (b.e - b.s > a.e - a.s ? b : a));
    const usual = DS.daysBetween(DS.addDays(D.iso, -7), DS.addDays(D.iso, -1));
    const diff = t.used - DS.totals(usual).t.used / usual.length;
    return `You used the PC for <mark>${DS.fmt(t.used)}</mark>, ${DS.fmt(Math.abs(diff))} ${diff > 0 ? "more" : "less"} than on a usual day. Most of it was ${top[0].name.toLowerCase()}, then ${top[1].name.toLowerCase()}. The longest stretch without a break was ${DS.fmt(best.e - best.s)}, from ${DS.hhmm(best.s)}. You left the PC ${runs.filter((r) => r.id === "away").length} times.`;
  }

  D.looks.story = {
    title: "Розповідь",
    idea: "День розказаний реченнями, як запис у щоденнику, який програма веде сама. Чисел мало, і кожне з поясненням.",
    tryIt: "клікніть на підкреслений час, щоб побачити, що було всередині.",
    weak: "повільніше порівнювати дні; для цифр тижня потрібні таблиці.",
    draw(root) {
      const runs = D.runs(D.iso, 900);
      let part = "";
      const lines = runs
        .map((r, i) => {
          const head = partOf(r.s) === part ? "" : `<h2>${(part = partOf(r.s))}</h2>`;
          return `${head}<div class="line"><time>${DS.hhmm(r.s)}</time><div><p>${sentence(r, i, i === runs.length - 1)}</p>${open === i ? details(r) : ""}</div></div>`;
        })
        .join("");
      root.innerHTML = `<aside><h1>Saturday,<br>December 19</h1><nav>${D.nav(["Today", "Yesterday", "This week", "This month", "Pick a day"], "Today")}</nav><nav class="low">${D.nav(["Categories", "Privacy", "Settings"])}</nav></aside><article><p class="intro">${intro(DS.totals([D.iso]).t, runs)}</p>${lines}</article>`;
      root.onclick = (e) => {
        const b = e.target.closest("[data-open]");
        if (!b) return;
        const i = Number(b.dataset.open);
        const top = root.querySelector("article").scrollTop;
        open = open === i ? null : i;
        this.draw(root);
        root.querySelector("article").scrollTop = top;
      };
    },
  };
})();
