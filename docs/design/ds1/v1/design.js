/* The choice of design and the calm mode (Settings → General → Look). Both
   designs keep one state; here each is a page, so a choice opens the other. */
(function () {
  const V = window.V1;
  const S = V.S;
  const DESIGNS = [
    ["ledger", "Ledger", "Your day stays on the left, the numbers scroll on the right. The default.", "../v2/index.html"],
    ["classic", "Classic", "Everything in one flow: the day as a strip, then sites, games and apps side by side.", "../v1/index.html"],
  ];
  const current = document.documentElement.dataset.design;

  V.designButtons = () => DESIGNS.map(([k, name]) => `<button data-act="design" data-v="${k}" aria-pressed="${k === current}">${name}</button>`).join("");

  const picture = { classic: "<i></i><i></i><span><i></i><i></i><i></i></span>", ledger: "<i></i><span><i></i><i></i><i></i></span>" };
  V.lookCard = function (themeRow) {
    const cards = DESIGNS.map(
      ([k, name, about]) => `<button class="look" data-act="design" data-v="${k}" aria-pressed="${k === current}"><span class="look-pic ${k}" aria-hidden="true">${picture[k]}</span><b>${name}</b><span class="faint">${about}</span></button>`,
    ).join("");
    return `<section class="card"><h2 class="card-title">Look</h2><div class="looks" role="group" aria-label="Design">${cards}</div>
      <div class="set-row" data-search="calm mode less on the screen charts explanations"><div class="grow"><b>Calm mode</b><div class="faint">Leaves the numbers and hides the extras: the chart of categories and short explanations.</div></div><span class="switch"><input type="checkbox" data-proto="calm" aria-label="Calm mode" ${S.calm ? "checked" : ""}><span></span></span></div>
      ${themeRow}
      <div class="set-row" data-search="how to read this page guide help"><div class="grow"><b>How to read the dashboard</b><div class="faint">The short guide from the first start.</div></div><button class="btn" data-act="guide" data-on="1">Show again</button></div></section>`;
  };

  V.actions.design = function (el) {
    const next = DESIGNS.find(([k]) => k === el.dataset.v);
    if (next[0] === current) return;
    V.save();
    location.href = `${next[3]}#${S.screen}`;
  };
})();
