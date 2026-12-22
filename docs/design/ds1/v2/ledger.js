/* Version 2 "Ledger": how its screens differ from version 1. A screen is a
   rail and one column of sections under rules; behaviour comes from v1. */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;
  const wrap = (rail, body, kind = "") => `<div class="lg-wrap">${rail}<div class="lg-body ${kind}">${body}</div></div>`;
  /* Splits a version 1 screen into its header and the rest. */
  function parts(html) {
    const i = html.indexOf("</header>") + 9;
    return [html.slice(0, i), html.slice(i)];
  }

  V.hasStrip = () => false; /* the rail replaces the strip */
  V.GUIDE[0] = ["Left: your day", "It runs from morning to night. Click a part to see what was in it."];
  V.GUIDE[1] = ["Right: where the time went", "The big number is all your time. Below it are sites, programs and games, each with the longest first."];

  /* ---- dashboard ---- */
  const classicDashboard = V.screens.dashboard.render;
  function dashboard() {
    const isos = DS.rangeDays(S.range, S.iso);
    const tot = DS.totals(isos, S.level === "detailed" ? { state: S.filter } : null);
    if (DS.empty || (!tot.t.used && !tot.t.w)) return classicDashboard();
    const stretch = S.range === "day" ? V.stretchCard(S.iso) : "";
    if (S.level === "detailed") return V.header({ levels: true, now: true }) + wrap(V.rail(isos), V.guide() + stretch + V.nowBand() + V.detailed(tot, isos));
    const blocks = ["browser", "apps", "games"].map((b) => V.block(b, tot)).join("");
    const extras = S.level === "intermediate" ? V.productivity(tot) : "";
    return V.header({ levels: true, now: true }) + wrap(V.rail(isos), V.guide() + stretch + V.summaryCard(tot) + V.nowBand() + blocks + V.shareCard(tot) + extras + V.background(tot), "dash");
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
    return head + wrap(`<aside class="card rail-list index"></aside>`, body);
  };
  privacy.mount = function (root) {
    classicPrivacy.mount(root);
    const titles = [...root.querySelectorAll(".lg-body .card-title")];
    const index = root.querySelector(".index");
    index.innerHTML = `<h2 class="card-title">On this page</h2>` + titles.map((h, i) => `<button data-i="${i}"><b>${DS.esc(h.textContent)}</b></button>`).join("");
    index.addEventListener("click", (e) => {
      const b = e.target.closest("[data-i]");
      if (b) titles[b.dataset.i].scrollIntoView({ block: "start", behavior: "smooth" });
    });
  };
})();
