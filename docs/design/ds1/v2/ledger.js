/* Version 2 "Ledger": how its screens differ from version 1. A screen is a
   rail and one column of sections under rules; behaviour comes from v1. */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;
  const wrap = (rail, body) => `<div class="lg-wrap">${rail}<div class="lg-body">${body}</div></div>`;
  /* Splits a version 1 screen into its header and the rest. */
  function parts(html) {
    const i = html.indexOf("</header>") + 9;
    return [html.slice(0, i), html.slice(i)];
  }

  /* ---- the summary as a table ---- */
  V.hasStrip = () => false; /* the rail replaces the strip */
  const WHEN = { week: "this week", month: "this month", custom: "in this period" };

  function mainNumber(used) {
    const live = S.range === "day" && S.iso === DS.todayIso;
    const [, words, sec] = DS.fmt(used, true).match(/^(.*?)(?: (\d+\u00a0s))?$/);
    return `<div class="lead-num" data-live>${words}${live && sec ? ` <small>${sec}</small>` : ""}</div>`;
  }
  V.summaryCard = function (tot) {
    const t = tot.t;
    const when = S.range !== "day" ? WHEN[S.range] : S.iso === DS.todayIso ? "today" : "this day";
    const rows = [["active", "Active", t.a + t.pending], ["passive", "Passive", t.p], ["afk", "AFK", t.k]]
      .map(([cls, name, v]) => `<tr><th scope="row"><i class="sw ${cls}"></i>${name}</th><td class="sum-bar"><i class="${cls}" data-live style="width:${t.used ? (v / t.used) * 100 : 0}%"></i></td><td data-live>${DS.fmt(v)}</td><td class="muted" data-live>${DS.pct(v, t.used)} %</td></tr>`)
      .join("");
    return `<section class="lead"><h2>Used ${when}</h2>${mainNumber(t.used)}
      <table class="sum">${rows}<tr class="rest"><th scope="row">Away and desktop</th><td></td><td>${DS.fmt(t.w + t.d)}</td><td>not counted</td></tr></table></section>`;
  };

  /* ---- dashboard ---- */
  const classicDashboard = V.screens.dashboard.render;
  function dashboard() {
    const isos = DS.rangeDays(S.range, S.iso);
    const tot = DS.totals(isos, S.level === "detailed" ? { state: S.filter } : null);
    if (DS.empty || (!tot.t.used && !tot.t.w)) return classicDashboard();
    const stretch = S.range === "day" ? V.stretchCard(S.iso) : "";
    if (S.level === "detailed") return V.header({ levels: true }) + wrap(V.rail(isos), stretch + V.detailed(tot, isos));
    const blocks = ["browser", "apps", "games"].map((b) => V.block(b, tot)).join("");
    const extras = S.level === "intermediate" ? V.productivity(tot) : "";
    return V.header({ levels: true }) + wrap(V.rail(isos), V.summaryCard(tot) + V.nowBar() + stretch + blocks + V.shareCard(tot) + extras + V.background(tot));
  }
  V.screens.dashboard.render = dashboard;

  /* ---- weekly report ---- */
  const classicReport = V.screens.reports.render;
  V.screens.reports.render = function () {
    const [head, body] = parts(classicReport());
    return DS.empty ? head + body : head + wrap(V.weeksRail(), body);
  };

  /* ---- categories: the cards become the rail ---- */
  const classicOverview = V.catsOverview;
  V.catsOverview = () => `<div class="lg-wrap cats-wrap">${classicOverview()}</div>`;

  /* ---- privacy: an index of the page on the rail ---- */
  const privacy = V.screens.privacy;
  const classicPrivacy = { render: privacy.render, mount: privacy.mount };
  privacy.render = function () {
    const [head, body] = parts(classicPrivacy.render());
    return head + wrap(`<aside class="rail-list index" aria-label="On this page"></aside>`, body);
  };
  privacy.mount = function (root) {
    classicPrivacy.mount(root);
    const titles = [...root.querySelectorAll(".lg-body .card-title")];
    const index = root.querySelector(".index");
    index.innerHTML = titles.map((h, i) => `<button data-i="${i}"><b>${DS.esc(h.textContent)}</b></button>`).join("");
    index.addEventListener("click", (e) => {
      const b = e.target.closest("[data-i]");
      if (b) titles[b.dataset.i].scrollIntoView({ block: "start", behavior: "smooth" });
    });
  };
})();
