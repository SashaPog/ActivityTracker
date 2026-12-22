/* Version 1 "Classic": day strip, week strips, donut, heatmap, small bars. */
(function () {
  const DS = window.DS;
  const V = window.V1;
  const S = V.S;
  const STATE = { a: "active", p: "passive", k: "afk", w: "away", d: "desktop", pending: "pending", nodata: "nodata" };
  const STATE_NAME = { a: "Active", p: "Passive", k: "AFK", w: "Away", d: "Desktop", pending: "Pending", nodata: "No data" };
  V.STATE = STATE;
  V.STATE_NAME = STATE_NAME;

  function span(isos) {
    return S.fit === "active" ? DS.activeSpan(isos) : [DS.dayStartHour * 3600, DS.dayStartHour * 3600 + 86400];
  }

  function bars(iso, lo, hi, colorOf) {
    return DS.stripBars(iso)
      .bars.filter((b) => b.e > lo && b.s < hi)
      .map((b) => {
        const l = ((Math.max(b.s, lo) - lo) / (hi - lo)) * 100;
        const w = ((Math.min(b.e, hi) - Math.max(b.s, lo)) / (hi - lo)) * 100;
        const cls = colorOf ? "" : STATE[b.st];
        const style = colorOf ? colorOf(b) : "";
        return `<i class="${cls}" style="left:${l.toFixed(3)}%;width:${w.toFixed(3)}%;${style}" data-s="${b.s}" data-e="${b.e}" data-st="${b.st}"></i>`;
      })
      .join("");
  }

  function ticks(lo, hi) {
    const hours = (hi - lo) / 3600;
    const step = hours <= 6 ? 1 : hours <= 12 ? 2 : hours <= 18 ? 3 : 4;
    let out = "";
    for (let t = lo; t <= hi; t += step * 3600) out += `<span style="left:${((t - lo) / (hi - lo)) * 100}%">${DS.hhmm(t)}</span>`;
    return `<div class="ticks">${out}</div>`;
  }

  V.dayStrip = function (iso) {
    const [lo, hi] = span([iso]);
    const legend = ["a", "p", "k", "d", "w", "nodata"].concat(iso === DS.todayIso ? ["pending"] : []);
    return `<div class="strip-wrap" data-strip="${iso}"><div class="strip">${bars(iso, lo, hi)}</div>${ticks(lo, hi)}</div>
      <div class="legend inline">${legend.map((k) => `<span class="lg-name"><i class="sw ${STATE[k]}"></i>${STATE_NAME[k]}</span>`).join("")}</div>`;
  };

  V.weekStrips = function (isos) {
    const [lo, hi] = span(isos);
    const rows = isos
      .map((iso) => `<span title="${DS.shortDate(iso)}">${DS.DAYS[DS.weekday(iso)]}</span><div class="strip mini" data-strip="${iso}">${bars(iso, lo, hi)}</div>`)
      .join("");
    return `<div class="week-strips">${rows}<span></span>${ticks(lo, hi)}</div>`;
  };

  /* Strip tooltip: the bar under (or nearest to) the pointer. */
  V.mountStrips = function (root) {
    root.querySelectorAll(".strip").forEach((strip) => {
      strip.addEventListener("mousemove", (e) => showTip(strip, e));
      strip.addEventListener("mouseleave", hideTip);
    });
  };
  let tip;
  function showTip(strip, e) {
    const near = [...strip.children].reduce((best, el) => {
      const r = el.getBoundingClientRect();
      const d = e.clientX < r.left ? r.left - e.clientX : e.clientX > r.right ? e.clientX - r.right : 0;
      return !best || d < best.d ? { el, d } : best;
    }, null);
    if (!near || near.d > 8) return hideTip();
    const b = near.el.dataset;
    const iso = strip.closest("[data-strip]").dataset.strip;
    const seg = DS.stripBars(iso).bars.find((x) => String(x.s) === b.s);
    const what = seg && seg.seg ? DS.label(seg.seg).name : b.st === "nodata" ? "The tracker was not running" : "";
    const text = `<b>${STATE_NAME[b.st]}${what ? " · " + DS.esc(what) : ""}</b>${DS.hhmm(+b.s)}–${DS.hhmm(+b.e)} · ${DS.fmt(b.e - b.s)}`;
    V.showTip(text, (w, h) => [e.clientX - 20, strip.getBoundingClientRect().top - h - 8]);
  }
  /* The one tooltip of the page: place(width, height) → [left, top]. */
  V.showTip = function (html, place) {
    tip = tip || document.body.appendChild(Object.assign(document.createElement("div"), { className: "tip" }));
    tip.innerHTML = html;
    const [left, top] = place(tip.offsetWidth, tip.offsetHeight);
    tip.style.left = Math.max(8, Math.min(left, innerWidth - tip.offsetWidth - 8)) + "px";
    tip.style.top = top + "px";
  };
  function hideTip() {
    tip && tip.remove();
    tip = null;
  }
  V.hideTip = hideTip;

  /* Donut of shares: parts [{used, color}] → svg. */
  V.donut = function (parts, total, centre) {
    const R = 52;
    const C = 2 * Math.PI * R;
    let off = 0;
    const arcs = parts
      .filter((p) => p.used > 0)
      .map((p) => {
        const len = (p.used / total) * C;
        const arc = `<circle r="${R}" cx="64" cy="64" fill="none" stroke="var(${p.color})" stroke-width="16" stroke-dasharray="${Math.max(len - 2, 0.5)} ${C}" stroke-dashoffset="${-off}" transform="rotate(-90 64 64)"><title>${DS.esc(p.name)} ${DS.pct(p.used, total)} %</title></circle>`;
        off += len;
        return arc;
      })
      .join("");
    return `<svg class="donut" viewBox="0 0 128 128" role="img" aria-label="Category share"><circle r="${R}" cx="64" cy="64" fill="none" stroke="var(--track)" stroke-width="16"/>${arcs}<text x="64" y="60" text-anchor="middle" class="donut-n">${centre[0]}</text><text x="64" y="78" text-anchor="middle" class="donut-l">${centre[1]}</text></svg>`;
  };

  /* Hour × weekday heatmap: the average over the period. */
  V.heatmap = function (isos) {
    const order = [...Array(24).keys()].map((i) => (i + DS.dayStartHour) % 24);
    const head = order.map((h, i) => `<span class="hm-h">${i % 3 === 0 ? String(h).padStart(2, "0") : ""}</span>`).join("");
    const cell = (r, d, h) => {
      const v = r.hours[h];
      return `<i style="opacity:${v ? 0.15 + Math.min(1, v / 3600) * 0.85 : 0}" title="${DS.DAYS[d]} ${String(h).padStart(2, "0")}:00 · ${DS.fmt(v)}${r.days > 1 ? ` on average, ${r.days} days` : ""}"></i>`;
    };
    const rows = DS.heatmapAverage(isos)
      .map((r, d) => `<span class="hm-d">${DS.DAYS[d]}</span>${order.map((h) => cell(r, d, h)).join("")}`)
      .join("");
    const key = [0.15, 0.4, 0.7, 1].map((o) => `<i style="opacity:${o}"></i>`).join("");
    return `<div class="heatmap"><span></span>${head}${rows}</div><div class="hm-key">a few minutes ${key} the whole hour</div>`;
  };

  /* One bar per day of a period. */
  V.periodBars = function (isos, values, show, label) {
    const max = Math.max(1, ...values);
    const bars = isos.map((iso, i) => `<i style="height:${(values[i] / max) * 100}%" title="${DS.DAYS[DS.weekday(iso)]}, ${DS.shortDate(iso)} · ${show(values[i])}"></i>`).join("");
    const mid = isos[Math.floor((isos.length - 1) / 2)];
    const names = isos.length <= 7 ? isos.map((iso) => DS.DAYS[DS.weekday(iso)]) : [isos[0], mid, isos[isos.length - 1]].map(DS.shortDate);
    return `<div class="hbars" role="img" aria-label="${label}">${bars}</div><div class="hbars-x ${isos.length <= 7 ? "each" : ""}">${names.map((n) => `<span>${n}</span>`).join("")}</div>`;
  };

  /* 24 small bars, from the day start. */
  V.hourBars = function (hours, label) {
    const order = [...Array(24).keys()].map((i) => (i + DS.dayStartHour) % 24);
    const max = Math.max(1, ...hours);
    return `<div class="hbars" role="img" aria-label="${label}">${order
      .map((h) => `<i style="height:${(hours[h] / max) * 100}%" title="${String(h).padStart(2, "0")}:00 · ${hours[h]}"></i>`)
      .join("")}</div><div class="hbars-x"><span>${DS.hhmm(DS.dayStartHour * 3600)}</span><span>${DS.hhmm((DS.dayStartHour + 12) * 3600)}</span><span>${DS.hhmm((DS.dayStartHour + 23) * 3600)}</span></div>`;
  };
})();
