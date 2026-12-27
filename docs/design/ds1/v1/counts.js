/* Version 1: Settings → Passive and Settings → Background (task 7.12.4).
   What keeps time passive, what is recorded beside the window in front, and
   the two lists of each, one of them working at most. */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;
  const SIGNALS = ["Sound", "Video", "Fullscreen", "Mic"];
  const DEFAULTS = { App: [180, SIGNALS], Browser: [180, SIGNALS], Game: [60, ["Video", "Mic"]], System: [180, SIGNALS] };
  const APPS = [["VS Code", "App"], ["Google Chrome", "Browser"], ["Telegram", "App"], ["Discord", "App"], ["Aion 2", "Game"], ["Elden Ring", "Game"], ["Factorio", "Game"], ["Firefox", "Browser"], ["Spotify", "App"], ["VLC", "App"], ["Slack", "App"], ["Word", "App"], ["Figma", "App"], ["Terminal", "App"]];
  const PARTS = {
    passive: {
      title: "Passive",
      intro: "When you don't touch anything longer than “Idle after”, the time stays passive only if something below happens. Otherwise it is AFK.",
      tabs: [["rules", "Rules"], ["seen", "Seen lately"], ["apps", "Apps and games"], ["block", "Block list"], ["allow", "Allow list"]],
      rules: [["Sound", "The app in front plays sound. Not for games."], ["Video", "A video plays in the window in front. A video elsewhere doesn't count."], ["Fullscreen", "The app covers the whole screen. Not for games."], ["Microphone", "For the app that holds the call, and for games."]],
      seen: [["Apps", [["Spotify", "Sound · 2 h 05 min"], ["Discord", "Microphone · 1 h 12 min"], ["VLC", "Video · 15 min"], ["Telegram", "Microphone · 12 min"], ["VS Code", "Fullscreen · 7 min"], ["Slack", "Microphone · 6 min"], ["Figma", "Fullscreen · 3 min"]]], ["Sites", [["youtube.com", "Video · 5 h 10 min"], ["twitch.tv", "Video · 48 min"], ["example.com", "Video · 9 min"], ["vimeo.com", "Video · 2 min"]]], ["Games", [["Aion 2", "Microphone · 3 h 20 min"], ["Elden Ring", "Microphone · 40 min"]]]],
      column: "Passive time, last 7 days",
      block: ["Everything can be passive except what is in this list. What is in it is AFK when you are idle.", "Never passive"],
      allow: ["Only what is in this list can be passive.", "Can be passive"],
      warn: "Everything that is not in the allow list becomes AFK when you are idle, and AFK is not used time. Past time is not changed.",
    },
    background: {
      title: "Background",
      intro: "What plays beside the window in front is shown apart and is never part of used time.",
      tabs: [["rules", "Rules"], ["seen", "Seen lately"], ["block", "Block list"], ["allow", "Allow list"]],
      rules: [["On screen", "It can be heard, and its window can be seen beside the one in front."], ["Sound only", "It can be heard and can't be seen. Music is always here."], ["Never", "Games, and the window in front."]],
      seen: [["Apps", [["Spotify", "Sound only · 12 h 30 min"], ["Discord", "On screen · 6 h 04 min"], ["VLC", "On screen · 40 min"], ["Telegram", "Sound only · 18 min"], ["Slack", "Sound only · 6 min"], ["Firefox", "Sound only · 3 min"]]], ["Sites", [["youtube.com", "On screen · 3 h 11 min"], ["twitch.tv", "On screen · 35 min"], ["soundcloud.com", "Sound only · 14 min"], ["reddit.com", "Sound only · 5 min"], ["example.com", "On screen · 4 min"], ["vimeo.com", "On screen · 2 min"]]]],
      column: "Where it went, last 7 days",
      block: ["Everything is recorded except what is in this list.", "Not recorded"],
      allow: ["Only what is in this list is recorded.", "Recorded"],
      warn: "A new app or site is not recorded until you add it to the allow list. Its background time is lost and can't be restored.",
    },
  };
  const SHORT = 5;
  const SHORT_APPS = 8;
  S.counts = Object.assign({ tab: { passive: "rules", background: "rules" }, on: { passive: null, background: null }, lists: { passive: { block: ["youtube.com", "VLC"], allow: [] }, background: { block: ["Telegram", "Slack", "vimeo.com"], allow: [] } }, changes: { Discord: { idle: 600 }, VLC: { signals: ["Sound", "Video"] } }, search: "", filter: "All" }, S.counts);
  const C = S.counts;
  /* The list open in a window: redrawn after a change. */
  let opened = null;

  const tile = (name) => V.tile({ kind: name.includes(".") ? "site" : "app", name });
  const named = (name) => `<span class="cnt-name">${tile(name)}<span>${DS.esc(name)}</span></span>`;
  const table = (head, rows) => `<table class="table ${head.length > 2 ? "cnt-table" : "cnt-list"}"><thead><tr>${head.map((h) => `<th>${h}</th>`).join("")}</tr></thead><tbody>${rows.join("")}</tbody></table>`;

  /* The first rows on the page; the rest opens in a window of its own. */
  function long(id, title, head, rows, short) {
    const more = rows.length > short ? `<button class="link-btn" data-act="cnt-more" data-id="${id}">+ ${rows.length - short} more</button>` : "";
    return table(head, rows.slice(0, short)) + more;
  }

  function seenRows(part, group) {
    const names = PARTS[part].seen.find(([g]) => g === group)[1];
    return names.map(([name, went]) => {
      const add = ["block", "allow"].map((list) => {
        const has = C.lists[part][list].includes(name);
        return `<button class="link-btn" data-act="cnt-add" data-part="${part}" data-list="${list}" data-name="${DS.esc(name)}" ${has ? "disabled" : ""}>${has ? "In" : "Add to"} ${list} list</button>`;
      });
      return `<tr><td>${named(name)}</td><td data-label="${PARTS[part].column}"><i class="cnt-dot"></i>${went}</td><td class="cnt-actions">${add.join("")}</td></tr>`;
    });
  }

  function appRows() {
    const keep = { All: () => true, "Changed by me": (n) => n in C.changes, Games: (n, k) => (C.changes[n]?.kind ?? k) === "Game" }[C.filter];
    return APPS.filter(([n, k]) => keep(n, k) && n.toLowerCase().includes(C.search.toLowerCase())).map(([name, detected]) => {
      const mine = C.changes[name] || {};
      const [idle, standard] = DEFAULTS[mine.kind || detected];
      const signals = mine.signals || standard;
      const n = DS.esc(name);
      const kinds = ["App", "Game", "Browser"].map((k) => `<option ${mine.kind === k ? "selected" : ""}>${k}</option>`).join("");
      const checks = SIGNALS.map((s) => `<label class="cnt-check"><input type="checkbox" data-cnt="signal" data-name="${n}" value="${s}" ${signals.includes(s) ? "checked" : ""}>${s}</label>`).join("");
      return `<tr><td>${named(name)}</td><td data-label="Kind"><select data-cnt="kind" data-name="${n}" aria-label="Kind of ${n}"><option value="">Automatic (${detected})</option>${kinds}</select></td>
        <td data-label="Idle after, s"><input type="number" data-cnt="idle" data-name="${n}" value="${mine.idle || ""}" placeholder="${idle}" aria-label="Idle after, ${n}"></td>
        <td data-label="Passive when"><div class="cnt-checks">${checks}${mine.signals ? `<button class="link-btn" data-act="cnt-default" data-name="${n}">Default</button>` : ""}</div></td></tr>`;
    });
  }

  /* What a "+ N more" opens: its title and table, by id. */
  function whole(id) {
    const [kind, part, rest] = id.split(":");
    if (kind === "apps") return ["Apps and games", table(["Name", "Kind", "Idle after, s", "Passive when"], appRows())];
    if (kind === "seen") return [rest, table(["Name", PARTS[part].column, ""], seenRows(part, rest))];
    return [PARTS[part][rest][1], table([PARTS[part][rest][1], ""], listRows(part, rest))];
  }

  const listRows = (part, list) => C.lists[part][list].map((name) => `<tr><td>${named(name)}</td><td class="cnt-actions"><button class="link-btn" data-act="cnt-remove" data-part="${part}" data-list="${list}" data-name="${DS.esc(name)}">Remove</button></td></tr>`);

  const card = (title, body) => `<section class="card"><h2 class="card-title">${title}</h2>${body}</section>`;

  function rules(part) {
    const on = C.on[part];
    const rows = PARTS[part].rules.map(([name, text]) => `<div class="set-row"><div class="grow"><b>${name}</b><div class="faint">${text}</div></div></div>`).join("");
    return card("Rules", `${rows}<p class="muted">${on ? `The ${on} list is on.` : "No list is on: everything goes by these rules."}</p>`);
  }

  function seen(part) {
    const blocks = PARTS[part].seen.map(([group, names]) => card(group, long(`seen:${part}:${group}`, group, ["Name", PARTS[part].column, ""], seenRows(part, group), Math.min(SHORT, names.length))));
    return `<p class="faint cnt-note">What was recorded lately. Adding to a list does not turn the list on.</p>${blocks.join("")}`;
  }

  function apps() {
    const found = appRows();
    const filters = ["All", "Changed by me", "Games"].map((f) => `<button data-act="cnt-filter" data-v="${f}" aria-pressed="${C.filter === f}">${f}</button>`).join("");
    const body = found.length ? long("apps:passive", "Apps and games", ["Name", "Kind", "Idle after, s", "Passive when"], found, SHORT_APPS) : `<p class="muted">Nothing matches.</p>`;
    return card("Apps and games", `<p class="faint">How long each may be idle, and what keeps it passive. Nothing ticked: it is never passive. A site goes by its browser.<br>Kind is found automatically; change it only if it is wrong. It picks the dashboard block and the defaults, and games are never recorded in the background.</p>
      <div class="cnt-bar"><input type="search" data-cnt="search" placeholder="Search apps and games" value="${DS.esc(C.search)}"><div class="seg small" role="group">${filters}</div></div>${body}`);
  }

  function list(part, which) {
    const [hint, title] = PARTS[part][which];
    const active = C.on[part] === which;
    const other = C.on[part] && !active ? `<p class="faint">Turning this one on turns the ${C.on[part]} list off: only one works.</p>` : "";
    const rows = listRows(part, which);
    return card(which === "block" ? "Block list" : "Allow list", `<p class="faint">${hint}</p>
      <div class="cnt-status ${active ? "on" : ""}"><span>This list is <b>${active ? "on" : "off"}</b>${active ? "." : ". It changes nothing."}</span><button class="btn ${active ? "" : "primary"}" data-act="cnt-turn" data-part="${part}" data-list="${which}">${active ? "Turn off" : "Turn on"}</button></div>
      ${which === "allow" ? `<p class="note warn">${DS.icon("info", 16)}<span>${PARTS[part].warn}</span></p>` : ""}${other}
      ${part === "background" ? `<div class="set-row"><div class="grow"><b>Also hide past time</b><div class="faint">While this list is on, what it keeps out is not shown for past days either. Nothing is deleted: turn it off to see it again.</div></div><span class="switch"><input type="checkbox"><span></span></span></div>` : `<p class="faint">Applies from now on: past time is not changed.</p>`}
      <div class="cnt-bar"><input type="text" placeholder="App or site to add" data-cnt-new><button class="btn" data-act="cnt-new" data-part="${part}" data-list="${which}">Add</button></div>
      ${rows.length ? long(`list:${part}:${which}`, title, [title, ""], rows, SHORT_APPS) : `<p class="muted">The list is empty.</p>`}`);
  }

  V.countsPage = function (part) {
    const tab = C.tab[part];
    const tabs = PARTS[part].tabs.map(([k, l]) => `<button data-act="cnt-tab" data-part="${part}" data-v="${k}" aria-pressed="${tab === k}">${l}${C.on[part] === k ? " (on)" : ""}</button>`).join("");
    const body = tab === "rules" ? rules(part) : tab === "seen" ? seen(part) : tab === "apps" ? apps() : list(part, tab);
    return `<div class="cnt"><p class="muted cnt-note">${PARTS[part].intro}</p><div class="cnt-tabs"><div class="seg" role="group" aria-label="${PARTS[part].title}">${tabs}</div></div>${body}</div>`;
  };

  function redraw() {
    V.render();
    const box = document.querySelector(".dialog .dialog-list");
    if (opened && box) box.innerHTML = whole(opened)[1];
  }

  function change(name, key, value) {
    const next = { ...C.changes[name], [key]: value || undefined };
    if (Object.values(next).every((v) => v === undefined)) delete C.changes[name];
    else C.changes[name] = next;
    redraw();
  }

  document.addEventListener("change", (e) => {
    const { cnt, name } = e.target.dataset;
    if (cnt === "search") {
      C.search = e.target.value;
      redraw();
    } else if (cnt === "signal") {
      const boxes = e.target.closest(".cnt-checks").querySelectorAll("input:checked");
      change(name, "signals", [...boxes].map((b) => b.value));
    } else if (cnt) change(name, cnt, e.target.value);
  });

  Object.assign(V.actions, {
    "cnt-tab": (el) => ((C.tab[el.dataset.part] = el.dataset.v), redraw()),
    "cnt-filter": (el) => ((C.filter = el.dataset.v), redraw()),
    "cnt-default": (el) => change(el.dataset.name, "signals", undefined),
    "cnt-turn": (el) => ((C.on[el.dataset.part] = C.on[el.dataset.part] === el.dataset.list ? null : el.dataset.list), redraw()),
    "cnt-add": (el) => (C.lists[el.dataset.part][el.dataset.list].push(el.dataset.name), redraw()),
    "cnt-remove": (el) => {
      const list = C.lists[el.dataset.part][el.dataset.list];
      list.splice(list.indexOf(el.dataset.name), 1);
      redraw();
    },
    "cnt-new": (el) => {
      const name = el.parentElement.querySelector("[data-cnt-new]").value.trim();
      if (name) C.lists[el.dataset.part][el.dataset.list].push(name);
      redraw();
    },
    "cnt-more": (el) => {
      opened = el.dataset.id;
      V.longList(...whole(opened));
    },
  });
})();
