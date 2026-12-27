/* Version 1 "Classic": menus, dialogs, toasts, the PIN dialog. */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;

  /* A small menu under (or above) an anchor. items: [label, fn, on?] or "-head". */
  V.menu = function (anchor, items, dir) {
    const pop = document.createElement("div");
    pop.className = "pop";
    pop.innerHTML = `<ul class="menu">${items
      .map((it, i) => (typeof it === "string" ? `<li class="head">${DS.esc(it)}</li>` : `<li><button data-i="${i}" class="${it[2] ? "on" : ""}">${DS.esc(it[0])}</button></li>`))
      .join("")}</ul>`;
    document.body.appendChild(pop);
    const r = anchor.getBoundingClientRect();
    const left = Math.min(r.left, innerWidth - pop.offsetWidth - 8);
    pop.style.left = left + "px";
    pop.style.top = (dir === "up" ? r.top - pop.offsetHeight - 4 : r.bottom + 4) + "px";
    const done = DS.onOutside(pop, () => pop.remove());
    pop.addEventListener("click", (e) => {
      const b = e.target.closest("button[data-i]");
      if (!b) return;
      done();
      items[b.dataset.i][1]();
    });
    pop.querySelector("button").focus();
  };

  /* A modal dialog. body: html; buttons: [label, fn(dialogEl) → false keeps it open, cls]. */
  /* A long list never grows the page: it opens in a window with its own scroll. */
  V.longList = function (title, html) {
    V.dialog(title, `<div class="dialog-list">${html}</div>`, [["Close"]]);
    document.querySelector(".dialog:last-of-type").classList.add("wide");
  };

  V.dialog = function (title, body, buttons, onMount) {
    const scrim = document.createElement("div");
    scrim.className = "scrim";
    scrim.innerHTML = `<div class="dialog" role="dialog" aria-modal="true" aria-label="${DS.esc(title)}"><h2>${DS.esc(title)}</h2>${body}<div class="actions">${buttons
      .map((b, i) => `<button class="btn ${b[2] || ""}" data-b="${i}">${DS.esc(b[0])}</button>`)
      .join("")}</div></div>`;
    document.body.appendChild(scrim);
    const dlg = scrim.firstChild;
    const close = () => scrim.remove();
    scrim.addEventListener("mousedown", (e) => e.target === scrim && close());
    scrim.addEventListener("keydown", (e) => e.key === "Escape" && close());
    dlg.addEventListener("click", (e) => {
      const b = e.target.closest("[data-b]");
      if (!b) return;
      const fn = buttons[b.dataset.b][1];
      if (!fn || fn(dlg) !== false) close();
    });
    onMount && onMount(dlg, close);
    (dlg.querySelector("input, select") || dlg.querySelector(".btn.primary") || dlg.querySelector(".btn")).focus();
    return close;
  };

  V.toast = function (text, action) {
    document.querySelectorAll(".toast").forEach((t) => t.remove());
    const t = document.createElement("div");
    t.className = "toast";
    t.innerHTML = `<span>${text}</span>${action ? `<button class="link-btn">${action[0]}</button>` : ""}`;
    document.body.appendChild(t);
    if (action) t.querySelector("button").onclick = () => (t.remove(), action[1]());
    setTimeout(() => t.remove(), 6000);
  };

  /* PIN (§6.5): 4–8 digits; the prototype's PIN is 1234. */
  V.askPin = function (why, then) {
    if (!S.pinSet || DS.view.unlocked) return then();
    const body = `<p class="muted">${DS.esc(why)}</p>
      <label class="field">PIN<input type="password" inputmode="numeric" maxlength="8" autocomplete="off" placeholder="4–8 digits"></label>
      <p class="faint" data-err></p>
      <p class="faint">Unlocked until the window closes or 5 min without use. <button class="link-btn" data-reset>Forgot the PIN?</button></p>`;
    V.dialog("Enter your PIN", body, [["Cancel"], ["Unlock", (d) => check(d), "primary"]], (d, close) => {
      const input = d.querySelector("input");
      input.addEventListener("keydown", (e) => e.key === "Enter" && check(d) !== false && close());
      d.querySelector("[data-reset]").onclick = () => (close(), V.resetPin());
    });
    function check(d) {
      if (d.querySelector("input").value !== "1234") {
        d.querySelector("[data-err]").textContent = "Wrong PIN. 4 tries left before a 60 s wait.";
        d.querySelector("[data-err]").style.color = "var(--danger)";
        return false;
      }
      DS.view.unlocked = true;
      then();
    }
  };
  V.resetPin = function () {
    V.dialog(
      "Reset the PIN?",
      `<p>This removes the PIN and <b>all privacy rules</b>. Hidden time keeps its time but loses its real names, and shows as its alias or "Private time". Aliases stay. From then on everything is recorded as usual.</p><p class="faint">There is no other way back: nothing leaves this PC, so there is no email recovery.</p>`,
      [["Cancel"], ["Reset PIN and rules", () => ((S.pinSet = false), V.render(), V.toast("PIN and privacy rules removed")), "primary danger"]],
    );
  };
})();
