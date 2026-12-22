/* Directions for version 2: the switcher around the sketches (for the owner,
   in Ukrainian; it is not part of any design). */
(function () {
  const D = window.DIR;
  const ORDER = ["map", "dial", "table", "story", "library", "metro"];
  const LETTERS = "ABCDEF";
  let current = ORDER.includes(location.hash.slice(1)) ? location.hash.slice(1) : ORDER[0];

  D.draw = function () {
    const look = D.looks[current];
    const tabs = ORDER.map((k, i) => `<button data-look="${k}" aria-pressed="${k === current}">${LETTERS[i]}. ${D.looks[k].title}</button>`).join("");
    document.getElementById("frame").innerHTML = `<div class="tabs">${tabs}</div><p>${look.idea} <b>Спробуйте:</b> ${look.tryIt} <b>Слабке місце:</b> ${look.weak}</p>`;
    const stage = document.getElementById("stage");
    stage.className = `look-${current}`;
    stage.innerHTML = `<div class="look"></div>`;
    look.draw(stage.firstChild);
  };
  function show(k) {
    current = k;
    location.hash = k;
    D.draw();
  }
  document.getElementById("frame").addEventListener("click", (e) => {
    const b = e.target.closest("[data-look]");
    if (b) show(b.dataset.look);
  });
  addEventListener("keydown", (e) => {
    if (e.target.tagName === "INPUT" || !["ArrowLeft", "ArrowRight"].includes(e.key)) return;
    const step = e.key === "ArrowRight" ? 1 : ORDER.length - 1;
    show(ORDER[(ORDER.indexOf(current) + step) % ORDER.length]);
  });
  addEventListener("hashchange", () => D.looks[location.hash.slice(1)] && location.hash.slice(1) !== current && show(location.hash.slice(1)));
  addEventListener("resize", D.draw);
  D.draw();
})();
