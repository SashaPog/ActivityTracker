/* Version 2 "Ledger": the calm look, a switch in the prototype's bar. The same
   numbers in the same places; calm.css takes away emphasis, not content. */
(function () {
  const V = window.V1;
  const S = V.S;
  if (new URLSearchParams(location.search).has("calm")) S.calm = true;

  const paint = V.render;
  V.render = function () {
    document.documentElement.toggleAttribute("data-calm", !!S.calm);
    paint();
    const label = `<label><input type="checkbox" data-proto="calm" ${S.calm ? "checked" : ""}> <b>Calm</b></label>`;
    document.querySelector("#proto [data-theme-toggle]").insertAdjacentHTML("beforebegin", label);
  };
})();
