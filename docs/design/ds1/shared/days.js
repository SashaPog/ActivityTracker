/* DS.1 prototype: days, ranges, live time, formatting. */
(function () {
  const DS = window.DS;
  const NBSP = "\u00a0";

  /* ---- dates (UTC, so time zones never shift a day) ---- */
  DS.date = (iso) => new Date(iso + "T00:00:00Z");
  DS.iso = (d) => d.toISOString().slice(0, 10);
  DS.addDays = (iso, n) => DS.iso(new Date(DS.date(iso).getTime() + n * 86400000));
  DS.weekday = (iso) => (DS.date(iso).getUTCDay() + 6) % 7; /* Mon = 0 */
  DS.monday = (iso) => DS.addDays(iso, -DS.weekday(iso));
  const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
  const DAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
  DS.MONTHS = MONTHS;
  DS.DAYS = DAYS;
  DS.longDate = (iso) => {
    const d = DS.date(iso);
    return `${DAYS[DS.weekday(iso)]}, ${MONTHS[d.getUTCMonth()]} ${d.getUTCDate()}, ${d.getUTCFullYear()}`;
  };
  DS.shortDate = (iso) => `${MONTHS[DS.date(iso).getUTCMonth()]} ${DS.date(iso).getUTCDate()}`;

  /* ---- live clock: 21:47:00 when the page opened, then real seconds ---- */
  const opened = Date.now();
  const [nh, nm] = DS.nowClock.split(":").map(Number);
  DS.nowSec = () => nh * 3600 + nm * 60 + Math.floor((Date.now() - opened) / 1000);
  DS.PENDING_S = 40;

  const sec = (hm) => {
    const [h, m] = hm.split(":").map(Number);
    return h * 3600 + m * 60;
  };

  function parseRow(r) {
    const seg = { s: sec(r[0]), e: sec(r[1]), st: r[2], app: r[3] || null, site: r[4] || "", title: r[5] || "" };
    if (seg.app && seg.app.startsWith("@")) {
      seg.alias = seg.app.slice(1);
      seg.app = "chrome";
    } else if (seg.app === "#") {
      seg.priv = "Private time";
      seg.app = null;
    } else if (seg.app === "#incognito") {
      seg.priv = "Private browsing";
      seg.app = "chrome";
    }
    return seg;
  }

  const parseBg = (r) => ({ s: sec(r[0]), e: sec(r[1]), kind: r[2], site: r[3], title: r[4] });

  /* ---- the store: Nov 30 … today ---- */
  const cache = {};
  DS.FIRST_DAY = "2026-11-30";
  DS.hasData = (iso) => iso >= DS.FIRST_DAY && iso <= DS.todayIso;
  DS.empty = false; /* the prototype's "empty database" switch */

  function build(iso) {
    if (iso === DS.todayIso) return { segs: DS.today.map(parseRow), bg: DS.todayBg.map(parseBg) };
    const seed = Number(iso.replaceAll("-", ""));
    const rows = DS.genDay(seed, DS.weekday(iso) >= 5);
    return { segs: rows.map(parseRow), bg: DS.genBg(seed, rows).map(parseBg) };
  }

  /* A day's segments; today's last one ends at now (it is live). */
  DS.day = function (iso) {
    if (DS.empty || !DS.hasData(iso)) return { segs: [], bg: [], live: false };
    cache[iso] = cache[iso] || build(iso);
    const d = cache[iso];
    if (iso !== DS.todayIso) return d;
    const now = DS.nowSec();
    const segs = d.segs.map((s, i) => (i === d.segs.length - 1 ? { ...s, e: now } : s));
    const bg = d.bg.map((b) => (b.e >= sec(DS.nowClock) ? { ...b, e: now } : b));
    return { segs, bg, live: true };
  };

  DS.daysBetween = function (from, to) {
    const out = [];
    for (let d = from; d <= to; d = DS.addDays(d, 1)) out.push(d);
    return out;
  };
  /* The user's own period (range "custom"). */
  DS.custom = { from: DS.addDays(DS.todayIso, -6), to: DS.todayIso };

  /* Days of a range: day | week | month, around iso; or the custom period. */
  DS.rangeDays = function (range, iso) {
    if (range === "day") return [iso];
    if (range === "custom") return DS.daysBetween(DS.custom.from, DS.custom.to);
    if (range === "week") return [0, 1, 2, 3, 4, 5, 6].map((i) => DS.addDays(DS.monday(iso), i));
    const d = DS.date(iso);
    const first = DS.iso(new Date(Date.UTC(d.getUTCFullYear(), d.getUTCMonth(), 1)));
    const out = [];
    for (let x = first; DS.date(x).getUTCMonth() === d.getUTCMonth(); x = DS.addDays(x, 1)) out.push(x);
    return out;
  };

  /* ---- formatting (§9.1): "3 h 20 min", seconds optional ---- */
  DS.fmt = function (s, withSec) {
    s = Math.max(0, Math.floor(s));
    const h = Math.floor(s / 3600);
    const m = Math.floor((s % 3600) / 60);
    const ss = s % 60;
    if (s < 60) return `${ss}${NBSP}s`;
    const parts = [];
    if (h) parts.push(`${h}${NBSP}h`);
    if (m || (!withSec && !h)) parts.push(`${m}${NBSP}min`);
    if (withSec) parts.push(`${ss}${NBSP}s`);
    return parts.join(" ");
  };
  DS.clock = function (s) {
    s = Math.max(0, Math.floor(s));
    const h = Math.floor(s / 3600);
    const m = Math.floor((s % 3600) / 60);
    const ss = String(s % 60).padStart(2, "0");
    return h ? `${h}:${String(m).padStart(2, "0")}:${ss}` : `${m}:${ss}`;
  };
  DS.hhmm = (s) => {
    const h = Math.floor(s / 3600) % 24;
    return `${String(h).padStart(2, "0")}:${String(Math.floor((s % 3600) / 60)).padStart(2, "0")}`;
  };
  DS.pct = (part, whole) => (whole ? Math.round((part / whole) * 100) : 0);
})();
