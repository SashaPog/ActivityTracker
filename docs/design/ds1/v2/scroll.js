/* Version 2 "Ledger": what the still left column needs: places kept over a
   render, a wheel that works anywhere, a rail as tall as the window allows. */
(function () {
  const V = window.V1;
  const S = V.S;
  const main = document.getElementById("main");
  const RIGHT = ".lg-body, .set-body, .book-parts, .co-detail";
  const COLUMNS = `${RIGHT}, .rail-box, .rail-list, .co-cards`;
  const still = () => getComputedStyle(main).overflowY === "hidden";

  /* The height the rail may take; asks for a second render when it changed. */
  function fitRail() {
    const box = main.querySelector(".rail-box");
    if (!box) return false;
    const rail = box.querySelector(".rail");
    const above = rail.getBoundingClientRect().top - box.getBoundingClientRect().top + box.scrollTop;
    const room = still() ? box.parentNode.clientHeight - above - 20 : 600;
    const changed = Math.abs(room - V.railRoom) > 1;
    V.railRoom = room;
    return changed;
  }

  const paint = V.render;
  const page = () => S.screen + (S.screen === "settings" ? S.setPage : "");
  let last = "";
  V.render = function () {
    const tops = [...main.querySelectorAll(COLUMNS)].map((el) => el.scrollTop);
    paint();
    if (fitRail()) paint();
    if (last === page()) main.querySelectorAll(COLUMNS).forEach((el, i) => (el.scrollTop = tops[i] || 0));
    last = page();
  };
  V.toTop = () => main.querySelectorAll(RIGHT).forEach((el) => (el.scrollTop = 0));

  /* Over the header or a column that fits, the wheel moves the right one. */
  main.addEventListener("wheel", (e) => {
    const column = e.target.closest(COLUMNS);
    const right = main.querySelector(RIGHT);
    if (e.defaultPrevented || e.ctrlKey || !right || !still()) return;
    if (!column || column.scrollHeight <= column.clientHeight) right.scrollTop += e.deltaY;
  }, { passive: true });

  addEventListener("resize", () => V.render());
})();
