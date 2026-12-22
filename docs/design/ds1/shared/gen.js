/* DS.1 prototype: other days, generated from a seed so every reload and
   every version shows the same numbers. Output has the shape of DS.today. */
(function () {
  const DS = window.DS;

  function rng(seed) {
    let s = seed >>> 0;
    return () => {
      s = (s * 1664525 + 1013904223) >>> 0;
      return s / 4294967296;
    };
  }

  const WORK = [
    [5, "code", "", "collector.rs — ActivityTracker"],
    [3, "code", "", "dashboard.tsx — ActivityTracker"],
    [2, "chrome", "github.com", "Pull requests · ActivityTracker"],
    [2, "chrome", "docs.rs", "tauri::Window — Rust"],
    [1, "chrome", "stackoverflow.com", "WebView2 transparent window"],
    [1, "chrome", "mail.google.com", "Inbox"],
    [1, "term", "", "cargo test"],
    [1, "tg", "", "Telegram"],
    [1, "chrome", "web.telegram.org", "Telegram Web"],
    [1, "obsidian", "", "Daily note"],
  ];
  const FUN = [
    [3, "chrome", "youtube.com", "Video essay"],
    [2, "@Reading", "", ""],
    [1, "chrome", "twitch.tv", "Live stream"],
    [2, "discord", "", "#general | Friends"],
  ];

  function pick(r, pool) {
    const total = pool.reduce((n, p) => n + p[0], 0);
    let x = r() * total;
    for (const p of pool) if ((x -= p[0]) < 0) return p;
    return pool[0];
  }

  function hm(min) {
    const h = Math.floor(min / 60);
    const m = Math.floor(min % 60);
    return `${String(h).padStart(2, "0")}:${String(m).padStart(2, "0")}`;
  }

  /* Fills [from, to) with blocks of the pool; may add AFK breaks. */
  function fill(out, r, from, to, pool, passiveSites) {
    let t = from;
    while (t < to - 3) {
      const p = pick(r, pool);
      const len = Math.min(to - t, 6 + Math.floor(r() * 50));
      const state = passiveSites.includes(p[2]) && r() < 0.6 ? "p" : "a";
      out.push([hm(t), hm(t + len), state, p[1], p[2], p[3]]);
      t += len;
      if (r() < 0.12 && t < to - 10) {
        const k = 5 + Math.floor(r() * 12);
        out.push([hm(t), hm(t + k), "k", p[1], p[2], p[3]]);
        t += k;
      }
      if (r() < 0.1 && t < to - 30) {
        const w = 10 + Math.floor(r() * 35);
        out.push([hm(t), hm(t + w), "w"]);
        t += w;
      }
    }
  }

  function game(out, r, from, len) {
    const app = r() < 0.7 ? "aion" : "cs2";
    const mid = from + Math.floor(len * 0.5);
    out.push([hm(from), hm(mid), "a", app, "", ""]);
    out.push([hm(mid), hm(mid + 9), "k", app, "", ""]);
    out.push([hm(mid + 9), hm(from + len), "a", app, "", ""]);
    return from + len;
  }

  /* weekend: later start, more fun; workday: work until the evening. */
  DS.genDay = function (seed, weekend) {
    const r = rng(seed);
    const out = [];
    const start = (weekend ? 10 * 60 : 8 * 60) + Math.floor(r() * 60);
    out.push([hm(start - 3), hm(start), "d"]);
    const lunch = 12 * 60 + 30 + Math.floor(r() * 30);
    fill(out, r, start, lunch, weekend ? FUN.concat(WORK.slice(0, 3)) : WORK, ["youtube.com"]);
    out.push([hm(lunch), hm(lunch + 45), "w"]);
    const eve = (weekend ? 15 * 60 : 17 * 60) + Math.floor(r() * 60);
    fill(out, r, lunch + 45, eve, weekend ? FUN : WORK, ["youtube.com", "twitch.tv"]);
    out.push([hm(eve), hm(eve + 50), "w"]);
    let t = eve + 50;
    if (weekend || r() < 0.55) t = game(out, r, t, 70 + Math.floor(r() * 120));
    fill(out, r, t, t + 40 + Math.floor(r() * 60), FUN, ["youtube.com", "twitch.tv"]);
    return out;
  };

  DS.genBg = function (seed, segs) {
    const r = rng(seed + 7);
    const out = [];
    const g = segs.find((s) => s[3] === "aion" || s[3] === "cs2");
    if (g && r() >= 0.3) out.push([g[0], g[1], "audio", "youtube.com", "lofi beats to code to"]);
    const work = segs.find((s) => s[3] === "code");
    if (work && r() < 0.6) out.unshift([work[0], work[1], "audio", "Spotify", ""]);
    return out;
  };
})();
