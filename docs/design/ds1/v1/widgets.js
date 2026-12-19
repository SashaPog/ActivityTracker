/* Version 1 "Classic": menus, dialogs, toasts, the PIN dialog, the date picker. */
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

  /* Date picker (P.5): pick a day, a week or a month at once. */
  V.datePicker = function (anchor) {
    let month = S.iso.slice(0, 7);
    const pop = document.createElement("div");
    pop.className = "pop cal";
    document.body.appendChild(pop);
    const r = anchor.getBoundingClientRect();
    pop.style.left = r.left + "px";
    pop.style.top = r.bottom + 6 + "px";
    const done = DS.onOutside(pop, () => pop.remove());
    function draw() {
      const first = month + "-01";
      const start = DS.monday(first);
      let html = `<div class="cal-head"><button class="btn icon-btn" data-m="-1" aria-label="Previous month">${DS.icon("prev", 16)}</button>
        <button class="link-btn cal-title" data-pick-month>${DS.MONTHS[Number(month.slice(5)) - 1]} ${month.slice(0, 4)}</button>
        <button class="btn icon-btn" data-m="1" aria-label="Next month" ${month >= DS.todayIso.slice(0, 7) ? "disabled" : ""}>${DS.icon("next", 16)}</button></div>
        <div class="cal-grid"><span></span>${DS.DAYS.map((d) => `<span class="cal-dow">${d.slice(0, 2)}</span>`).join("")}`;
      for (let w = 0; w < 6; w++) {
        const mon = DS.addDays(start, w * 7);
        if (w > 3 && mon.slice(0, 7) !== month) break;
        html += `<button class="cal-wk" data-week="${mon}" title="Pick this week" ${mon > DS.todayIso ? "disabled" : ""}>W${weekNo(mon)}</button>`;
        for (let i = 0; i < 7; i++) {
          const d = DS.addDays(mon, i);
          const cls = [d.slice(0, 7) !== month ? "out" : "", !DS.hasData(d) || DS.empty ? "nodata" : "", d === DS.todayIso ? "today" : "", d === S.iso ? "sel" : ""].join(" ");
          html += `<button class="cal-d ${cls}" data-day="${d}" ${d > DS.todayIso ? "disabled" : ""}>${Number(d.slice(8))}</button>`;
        }
      }
      pop.innerHTML = html + `</div><p class="faint cal-foot">Dimmed days have no data. Click a week number or the month name to pick it whole.</p>`;
    }
    pop.addEventListener("click", (e) => {
      const b = e.target.closest("button");
      if (!b || b.disabled) return;
      if (b.dataset.m) {
        const d = DS.date(month + "-01");
        d.setUTCMonth(d.getUTCMonth() + Number(b.dataset.m));
        month = DS.iso(d).slice(0, 7);
        return draw();
      }
      if (b.dataset.day) Object.assign(S, { range: "day", iso: b.dataset.day });
      else if (b.dataset.week) Object.assign(S, { range: "week", iso: b.dataset.week });
      else if (b.hasAttribute("data-pick-month")) Object.assign(S, { range: "month", iso: month + "-01" });
      else return;
      done();
      V.render();
    });
    draw();
  };
  function weekNo(iso) {
    const d = DS.date(iso);
    const thu = new Date(d.getTime() + (3 - DS.weekday(iso)) * 86400000);
    const jan1 = new Date(Date.UTC(thu.getUTCFullYear(), 0, 1));
    return Math.ceil(((thu - jan1) / 86400000 + 1) / 7);
  }
})();
