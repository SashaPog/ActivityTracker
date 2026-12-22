/* "How to read this page": shown until "Got it", again from Settings. */
(function () {
  const V = window.V1;
  const S = V.S;
  V.GUIDE = [
    ["First: how long", "The big number is all your time today. Below it is how much of it you were active."],
    ["Then: when and where", "The strip is your day from left to right. Under it are sites, programs and games, each with the longest first."],
    ["Top: how much you see", "Compact is the short version. Detailed adds pages, window titles and charts."],
  ];
  V.guide = () => (S.guideOff ? "" : `<section class="card guide"><div class="card-head"><h2 class="card-title">How to read this page</h2><span class="grow"></span><button class="btn primary" data-act="guide">Got it</button></div><div class="guide-parts">${V.GUIDE.map(([h, p]) => `<div><b>${h}</b><p>${p}</p></div>`).join("")}</div></section>`);
  V.toTop = () => (document.getElementById("main").scrollTop = 0);
  V.actions.guide = (el) => {
    S.guideOff = !el.dataset.on;
    if (S.screen !== "dashboard") return V.go("dashboard");
    V.render();
    if (el.dataset.on) V.toTop();
  };
})();
