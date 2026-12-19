/* Version 1 "Classic": the timeline screen (§9.3, 7.3) and "the day as a list". */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;
  const D0 = () => DS.dayStartHour * 3600;
  const tl = (S.tl = { lo: D0(), hi: D0() + 86400, by: "cat", view: "strips", sel: null });

  function colorOf(seg) {
    if (tl.by === "state" || !S.catsOn) return `var(--state-${{ a: "active", p: "passive", k: "afk" }[seg.st] || "desktop"})`;
    const c = DS.catOf(seg);
    if (c.cat === "private") return "var(--state-desktop)";
    const cat = DS.cat(c.cat);
    return cat ? `var(${cat.color})` : "var(--track-strong)";
  }

  /* Display smoothing scales with the zoom: wide views merge neighbours. */
  function bars(segs, lo, hi) {
    const minGap = (hi - lo) / 900;
    const out = [];
    for (const seg of segs) {
      if (seg.e <= lo || seg.s >= hi || seg.st === "w" || seg.st === "d") continue;
      const last = out[out.length - 1];
      const color = colorOf(seg);
      if (last && last.color === color && last.st === seg.st && seg.s - last.e < minGap) last.e = seg.e;
      else out.push({ s: seg.s, e: seg.e, st: seg.st, color, seg });
    }
    return out;
  }
  const pos = (t) => (((t - tl.lo) / (tl.hi - tl.lo)) * 100).toFixed(3) + "%";
  const width = (s, e) => (((Math.min(e, tl.hi) - Math.max(s, tl.lo)) / (tl.hi - tl.lo)) * 100).toFixed(3) + "%";

  function lane(iso) {
    const day = DS.day(iso);
    const main = bars(day.segs, tl.lo, tl.hi)
      .map((b, i) => `<i class="tl-bar st-${b.st}" data-i="${i}" style="left:${pos(Math.max(b.s, tl.lo))};width:${width(b.s, b.e)};--c:${b.color}"></i>`)
      .join("");
    const away = day.segs
      .filter((s) => s.st === "w" && s.e > tl.lo && s.s < tl.hi)
      .map((s) => `<span class="tl-away" style="left:${pos(Math.max(s.s, tl.lo))};width:${width(s.s, s.e)}">Away</span>`)
      .join("");
    const bg = day.bg
      .filter((b) => b.e > tl.lo && b.s < tl.hi)
      .map((b) => `<i class="tl-bg ${b.kind}" style="left:${pos(Math.max(b.s, tl.lo))};width:${width(b.s, b.e)}" title="${b.kind === "watch" ? "Watching" : "Listening"} · ${DS.esc(b.site)} · ${DS.fmt(b.e - b.s)}"></i>`)
      .join("");
    return `<div class="tl-lanes" data-lanes><span class="tl-lab">Main</span><div class="tl-lane main">${main}${away}</div>
      <span class="tl-lab">Background</span><div class="tl-lane bg">${bg}</div><span></span>${axis()}</div>`;
  }

  function axis() {
    const span = tl.hi - tl.lo;
    const steps = [60, 300, 600, 900, 1800, 3600, 7200, 10800];
    const step = steps.find((s) => span / s <= 14) || 14400;
    let out = "";
    for (let t = Math.ceil(tl.lo / step) * step; t <= tl.hi; t += step) out += `<span style="left:${pos(t)}">${DS.hhmm(t)}</span>`;
    const minor = span <= 3 * 3600 ? `<div class="tl-grid" style="background-size:${(60 / span) * 100}% 100%"></div>` : "";
    return `<div class="tl-axis">${out}${minor}</div>`;
  }

  function legend() {
    if (tl.by === "state" || !S.catsOn) return `<div class="legend inline">${["a", "p", "k"].map((k) => `<span class="lg-name"><i class="sw ${V.STATE[k]}"></i>${V.STATE_NAME[k]}</span>`).join("")}<span class="lg-name"><i class="sw tl-sw-away"></i>Away (gap)</span></div>`;
    const cats = DS.categories.filter((c) => !c.parent).map((c) => `<span class="lg-name"><i class="sw" style="background:var(${c.color})"></i>${c.name}</span>`).join("");
    return `<div class="legend inline">${cats}<span class="lg-name"><i class="sw" style="background:var(--track-strong)"></i>Uncategorized</span>
      <span class="lg-name"><i class="sw tl-sw-passive"></i>Passive: lighter</span><span class="lg-name"><i class="sw tl-sw-afk"></i>AFK: hatched</span></div>`;
  }

  function panel() {
    const seg = tl.sel;
    if (!seg) return `<aside class="card tl-panel muted"><h3 class="card-title">Click a bar</h3><p>The panel shows what it was and lets you make a category rule or hide it. There are no manual fixes: a rule changes every day the same way.</p></aside>`;
    const lab = DS.label(seg);
    const c = DS.catOf(seg);
    const cat = c.cat === "private" ? "Private time" : DS.cat(c.cat) ? DS.cat(c.cat).name : "Uncategorized";
    const url = seg.site && DS.urls[seg.site] && lab.kind === "site" ? `<dt>Address</dt><dd class="mono">${DS.esc(DS.urls[seg.site])}</dd>` : "";
    const named = lab.kind !== "alias" && lab.kind !== "private";
    return `<aside class="card tl-panel"><div class="card-head"><h3 class="card-title">${V.tile(lab)}${DS.esc(lab.name)}</h3><span class="grow"></span><button class="btn icon-btn" data-act="tl-close" aria-label="Close">${DS.icon("x", 16)}</button></div>
      <dl class="facts"><dt>Time</dt><dd>${DS.hhmm(seg.s)}–${DS.hhmm(seg.e)} · ${DS.fmt(seg.e - seg.s)}</dd><dt>State</dt><dd>${V.STATE_NAME[seg.st]}</dd>
      ${seg.title && named ? `<dt>Title</dt><dd>${DS.esc(seg.title)}</dd>` : ""}${url}${seg.app && named ? `<dt>App</dt><dd>${DS.esc(DS.apps[seg.app].name)}</dd>` : ""}
      ${S.catsOn ? `<dt>Category</dt><dd>${cat} · ${DS.levels[c.level]}</dd>` : ""}</dl>
      <div class="panel-actions">${S.catsOn && named ? `<button class="btn primary" data-act="tl-rule">${DS.icon("categories", 16)}Create a rule from this</button>` : ""}
      ${named ? `<button class="btn" data-act="tl-hide">${DS.icon("privacy", 16)}Hide this…</button>` : `<p class="faint">Nothing is stored below ${DS.esc(lab.name)}, so there is nothing to make a rule from.</p>`}</div></aside>`;
  }

  /* "The day as a list": stretches in order, merged by name. */
  function dayList(iso) {
    const rows = [];
    for (const seg of DS.day(iso).segs) {
      const name = seg.st === "w" ? "Away" : DS.label(seg).name;
      const last = rows[rows.length - 1];
      if (last && last.name === name) {
        last.e = seg.e;
        last.st[seg.st] = (last.st[seg.st] || 0) + seg.e - seg.s;
      } else rows.push({ name, s: seg.s, e: seg.e, seg, st: { [seg.st]: seg.e - seg.s } });
    }
    return `<ol class="daylist">${rows
      .map((r) => {
        const states = Object.entries(r.st).map(([k, v]) => `<span class="chip"><i class="sw ${V.STATE[k]}"></i>${V.STATE_NAME[k]} ${DS.fmt(v)}</span>`).join("");
        const away = r.seg.st === "w" || r.seg.st === "d";
        return `<li class="${away ? "away-row" : ""}"><span class="dl-time">${DS.hhmm(r.s)}</span><span class="dl-dot" style="background:${away ? "var(--state-away)" : colorOf(r.seg)}"></span>
          <span class="dl-name">${DS.esc(r.name)}</span><span class="dl-states">${states}</span><b>${DS.fmt(r.e - r.s)}</b></li>`;
      })
      .join("")}</ol>`;
  }

  function render() {
    S.range = "day";
    const head = V.header({ ranges: false, title: S.iso === DS.todayIso ? "Timeline · Today" : "Timeline" });
    if (DS.empty) return head + `<section class="card empty"><h3>Nothing on the timeline yet</h3><p>Each minute you use the PC shows here as a bar, with background music and videos on a thinner lane below.</p></section>`;
    const preset = (k, l) => `<button data-act="tl-preset" data-p="${k}">${l}</button>`;
    const by = S.catsOn ? `<div class="seg small">${[["cat", "By category"], ["state", "By state"]].map(([v, l]) => `<button data-act="tl-by" data-v="${v}" aria-pressed="${tl.by === v}">${l}</button>`).join("")}</div>` : "";
    const views = `<div class="seg">${[["strips", "Strips"], ["list", "As a list"]].map(([v, l]) => `<button data-act="tl-view" data-v="${v}" aria-pressed="${tl.view === v}">${l}</button>`).join("")}</div>`;
    if (tl.view === "list") return `${head}<div class="row">${views}</div><section class="card">${dayList(S.iso)}</section>`;
    return `${head}<div class="row">${views}<div class="seg small">${preset("whole", "Whole day")}${preset("active", "Active hours")}${preset("6", "6 h")}${preset("1", "1 h")}</div>
      <button class="btn icon-btn" data-act="tl-zoom" data-z="1.6" aria-label="Zoom out">−</button><button class="btn icon-btn" data-act="tl-zoom" data-z="0.6" aria-label="Zoom in">+</button>
      <span class="faint">${DS.hhmm(tl.lo)}–${DS.hhmm(tl.hi)} · wheel zooms · drag pans · Shift+drag zooms into a range</span><span class="grow"></span>${by}</div>
      <div class="tl-layout ${tl.sel ? "with-panel" : ""}"><section class="card">${lane(S.iso)}${legend()}</section>${panel()}</div>`;
  }

  function setSpan(lo, hi) {
    const min = 300;
    if (hi - lo < min) [lo, hi] = [(lo + hi) / 2 - min / 2, (lo + hi) / 2 + min / 2];
    const span = Math.min(hi - lo, 86400);
    lo = Math.max(D0(), Math.min(lo, D0() + 86400 - span));
    Object.assign(tl, { lo, hi: lo + span });
    V.render();
  }

  function mount(root) {
    const lanes = root.querySelector("[data-lanes] .tl-lane.main");
    if (!lanes) return;
    const segs = bars(DS.day(S.iso).segs, tl.lo, tl.hi);
    const tAt = (x) => tl.lo + ((x - lanes.getBoundingClientRect().left) / lanes.offsetWidth) * (tl.hi - tl.lo);
    lanes.addEventListener("wheel", (e) => {
      e.preventDefault();
      const span = tl.hi - tl.lo;
      if (e.shiftKey) return setSpan(tl.lo + Math.sign(e.deltaY) * span * 0.1, tl.hi + Math.sign(e.deltaY) * span * 0.1);
      const t = tAt(e.clientX);
      const k = e.deltaY > 0 ? 1.25 : 0.8;
      setSpan(t - (t - tl.lo) * k, t + (tl.hi - t) * k);
    }, { passive: false });
    lanes.addEventListener("mousedown", (e) => drag(e, lanes, tAt, segs));
    lanes.addEventListener("mousemove", (e) => {
      const el = e.target.closest(".tl-bar");
      if (!el) return V.hideTip();
      const seg = segs[el.dataset.i].seg;
      const lab = DS.label(seg);
      tipAt(e, `<b>${DS.esc(lab.name)}</b>${lab.kind === "site" || lab.kind === "app" || lab.kind === "browser" ? DS.esc(seg.title) + "<br>" : ""}${lab.kind === "site" && DS.urls[seg.site] ? `<span class="mono">${DS.esc(DS.urls[seg.site])}</span><br>` : ""}${V.STATE_NAME[seg.st]} · ${DS.hhmm(seg.s)}–${DS.hhmm(seg.e)} · ${DS.fmt(seg.e - seg.s)}`);
    });
    lanes.addEventListener("mouseleave", V.hideTip);
  }

  function drag(e, lanes, tAt, segs) {
    const x0 = e.clientX;
    const t0 = tAt(x0);
    const span0 = [tl.lo, tl.hi];
    let box = null;
    const move = (m) => {
      if (e.shiftKey) {
        box = box || lanes.appendChild(Object.assign(document.createElement("div"), { className: "tl-select" }));
        const a = Math.min(x0, m.clientX) - lanes.getBoundingClientRect().left;
        box.style.left = a + "px";
        box.style.width = Math.abs(m.clientX - x0) + "px";
      } else if (Math.abs(m.clientX - x0) > 3) {
        const dt = ((x0 - m.clientX) / lanes.offsetWidth) * (span0[1] - span0[0]);
        const lo = Math.max(D0(), Math.min(span0[0] + dt, D0() + 86400 - (span0[1] - span0[0])));
        tl.lo = lo;
        tl.hi = lo + span0[1] - span0[0];
        lanes.style.transform = `translateX(${m.clientX - x0}px)`; /* redrawn on release */
      }
    };
    const up = (u) => {
      document.removeEventListener("mousemove", move);
      document.removeEventListener("mouseup", up);
      if (box) return setSpan(Math.min(t0, tAt(u.clientX)), Math.max(t0, tAt(u.clientX)));
      if (Math.abs(u.clientX - x0) > 3) return V.render();
      const el = e.target.closest(".tl-bar");
      tl.sel = el ? segs[el.dataset.i].seg : null;
      V.render();
    };
    document.addEventListener("mousemove", move);
    document.addEventListener("mouseup", up);
  }

  let tip;
  function tipAt(e, html) {
    V.hideTip();
    tip = document.querySelector(".tip") || document.body.appendChild(Object.assign(document.createElement("div"), { className: "tip" }));
    tip.innerHTML = html;
    tip.style.left = Math.min(e.clientX + 12, innerWidth - tip.offsetWidth - 8) + "px";
    tip.style.top = e.clientY + 16 + "px";
  }

  Object.assign(V.actions, {
    "tl-preset"(el) {
      const p = el.dataset.p;
      if (p === "whole") return setSpan(D0(), D0() + 86400);
      if (p === "active") return setSpan(...DS.activeSpan([S.iso]));
      const h = Number(p) * 3600;
      const centre = S.iso === DS.todayIso ? DS.nowSec() - h / 2 : (tl.lo + tl.hi) / 2 - h / 2;
      setSpan(centre, centre + h);
    },
    "tl-zoom"(el) {
      const c = (tl.lo + tl.hi) / 2;
      const half = ((tl.hi - tl.lo) * Number(el.dataset.z)) / 2;
      setSpan(c - half, c + half);
    },
    "tl-by"(el) {
      tl.by = el.dataset.v;
      V.render();
    },
    "tl-view"(el) {
      tl.view = el.dataset.v;
      V.render();
    },
    "tl-close"() {
      tl.sel = null;
      V.render();
    },
    "tl-rule"() {
      V.ruleDialog(V.prefillRule(tl.sel));
    },
    "tl-hide"() {
      V.privacyDialog(V.prefillPrivacy(tl.sel));
    },
  });

  V.screens.timeline = { render, mount };
})();
