# Statistics

Days, definitions and live time. Crate `tracker-stats`. Part of the [specification](../SPEC.md).

### 5.2 Day boundaries and queries

- A "day" is `[local midnight + day_start_hour, next day same)` in the local time zone at query time.
- Queries clip segments to the range: `max(start, from)`, `min(end, to)`.
- Weeks run Monday to Sunday and months from the 1st; a multi-day range runs from the start of its first day to the start of the day after its last, so ranges tile.
- Daylight saving: a day start that falls in a skipped hour moves to the first valid local time after it; one in a repeated hour uses its first occurrence. Days can be 23 or 25 h long.
- A missing or invalid `day_start_hour` setting reads as the default, 4.
- All aggregation is SQL in `tracker-stats` and returns pre-aggregated rows to the UI. No raw segment lists are sent to the UI except for the timeline and detail views of one day.

## 8. Statistics definitions

| Metric | Definition |
| --- | --- |
| Desktop time | `main` time, away excluded, with no app, no alias and not private: the desktop, the taskbar or a minimized window (§3.1). It is **not** in active / passive / AFK or used time, nor in any block or top list; `stats_summary` reports it apart as `desktop_ms` and the dashboard shows it next to Away. |
| Used time | **the** total everywhere (summary, blocks, top entries): `main` time in states active + passive + afk. Away and desktop time are excluded. The summary's active / passive / AFK parts and their percentages always add up to it (there is no separate "tracked" total). |
| Played time (games) | active only |
| Open time (games) | the word the Games block uses for a game's used time ("played 1 h · open 1 h 30 min") |
| Top apps / sites / games | group by `app_id` / `site_id` (eTLD+1) / app with kind `game`; alias segments grouped by `alias_id` and shown under the alias name |
| Top entries (`stats_top`) | `main` layer, away excluded; ranked by used time, then active time, then name. Each entry reports its active, passive and AFK time and their sum, used time. Private segments form one "Private time" entry; desktop time is not listed. The **Apps** block covers apps of kind `app` or `system`; alias and private segments fall in the block of their app's kind (no app → Apps). |
| Block totals (`stats_blocks`) | `main` layer, away excluded: active, passive and AFK time and their sum (used time) per dashboard block, by the focused app's kind: **Browser** = `browser`, **Games** = `game`, **Apps** = everything else. Alias and private segments count in their app's block (no app → Apps); desktop time is in no block. Backs the Compact big numbers (§9.2). |
| Category share (planned) | used time per root category (children roll up, counted once) / total used time; Uncategorized and Private time are rows of their own (§5.3.7) |
| Productivity (planned) | used time per productivity level (§5.3) / total used time |
| Focus session (planned) | maximal run of consecutive active/passive `main` segments in the same category (NULL category → same app), ignoring interruptions ≤ 30 s; any AFK segment ends it (owner, Dec 19: AFK only exists after its threshold of 1–5 min, so a shorter pause is still active or passive). Reported over the range: longest, count ≥ 25 min, average, and the count per day. |
| Context switch (planned) | change of app (browsers: of site) between consecutive used segments, where the new one lasts ≥ 5 s. Reported per hour of used time, by hour for a day and by day for a longer range. |
| Heatmap (planned) | 7 × 24 grid: average used minutes per weekday-hour over the range; days without data are left out of the average. Not shown for a single day (§9.2) |
| Game session (planned) | run of segments of one game with gaps < 5 min; shows open, played (active), passive, afk |
| Trend (planned) | per root category: this week vs previous week, absolute and % delta |
| Background | `bg_watch` and `bg_audio` totals are shown separately, never added to used time |

### 9.9 Live time and results of the statistics commands

The commands with their arguments and results are the generated types (`app/src/api/generated.ts`) and the wrappers next to them. Here: the rules they follow.

- Stats commands take a `range`: `{kind: "ms", from_ms, to_ms}`, or `{kind: "day" | "week" | "month", day}` with a `DayKey` (`"YYYY-MM-DD"`), which Rust resolves in the local zone with `day_start_hour` (§5.2). Results carry the resolved `range`. `stats_current_day()` returns today's `DayKey`.
- `stats_top` takes `block` (`"browser"`, `"games"` or `"apps"`) and `limit` ≤ 500; it returns `{range, entries, total}` (`total`: entries before the limit, for "+ N more"), each entry with a `key` tagged by `type` (`app`/`alias` with an `id`, `private`; Browser block: `site` with a `domain` (eTLD+1, or `(browser)` for browser pages) and `no_site` for browser time without extension data), `name`, `exe_name` and `{active_ms, passive_ms, afk_ms, used_ms}`. Sites are grouped by registrable domain in Rust (`web/psl.rs` in `tracker-base`, an embedded public-suffix subset). `stats_summary` returns `{range, active_ms, passive_ms, afk_ms, away_ms, desktop_ms, used_ms}`.
- `stats_block_detail(range, block, key, limit)` takes a top entry's `key` as `stats_top` returns it and `limit` ≤ 500; it returns `{range, entries, total}`, each entry `{title, url, active_ms, passive_ms, afk_ms, used_ms}`: for a `site`, its pages (one per normalized URL across the domain's hosts, `title` the one it had for the most time); for an `app` or `no_site`, window titles (`url` null); `title` is null when none was stored. Alias and private keys have no entries (nothing is stored below them). Same ordering as `stats_top`.
- `stats_blocks(range)` returns `{range, browser, games, apps}`, each `{active_ms, passive_ms, afk_ms, used_ms}` (§8 block totals; `used_ms` is their sum).
- `stats_background(range)` returns `{range, watch_ms, audio_ms}` (§8 Background; clipped to the range). Planned: also the rows of the background card (§9.2): the stretches of a day in order, or the sums per source and kind of a longer range.
- `stats_strips(range)` returns `{range, days}`: one entry per day overlapping the range (at most 31), each `{day, range, bars}` with the day's full range and its `main`-layer bars `{start_ms, end_ms, state}`, clipped to the requested range. Adjacent segments of the same state up to 1 s apart are merged into one bar. `state` is `active`/`passive`/`afk`/`away`, or `desktop` for non-away time without an app, alias or private flag (§8: not used time); time with no segment has no bar.
- All of them take an optional `until_ms` (TS: `untilMs`): only stored time before it is counted; the result's `range` stays whole.
- **Live updates**: while a window exists, the app sends a `live` event every second (none while no window exists; the log records when sending starts and stops, with the count). Payload: `{settled_ms, now_ms, days, now}`.
  - `settled_ms`: stored `main` time before it is final. It is the end of what is written, or the start of the pending time once that has lasted 10 s (pending time is stored as `active` and may still be rewritten as AFK, §4.3). Shorter pending time counts as active.
  - `days`: the live time from `settled_ms` on, aggregated in Rust per day `{day, range, summary, blocks, bars}`: per-state totals `{active_ms, passive_ms, afk_ms, pending_ms, away_ms, desktop_ms}` for the summary and each block, and strip bars whose `state` may be `pending`.
  - `now`: `{label, site, state, since_ms, pending_since_ms}`; `label` is `{type: app|alias, name}`, `private`, `desktop` or `{type: away, reason}`. Privacy-filtered: names only, never titles or URLs; private time names no app and an alias never names the app behind it. `site`: with a browser in front under its own name (`app` label), the tab's registrable domain (eTLD+1), else `null`: never for alias, private, browser pages (`(browser)`) or time without extension data. The session (`since_ms`) is the browser's, so it does not restart on a tab switch. The Now bar shows "Google Chrome · youtube.com"; the overlay widgets show the same text (their `site` field follows the app item).
  - **Row in front**: `now.row` is `{block, key}` with `key` as the UI keys top entries (`app:3`, `alias:2`, `private`, `site:youtube.com`, `no_site`; ids and domains only), `null` for desktop and away; `now.page` is the URL of the page in front, only while Detailed is shown (`live_set_detail`) and never for alias or private time.
  - **Sites and pages**: each day also has `sites` and `pages`, lists of `{key, used_ms, current}` with the live time (pending included) of the Browser block's sites (`key`: registrable domain, or `(browser)`) and of their pages (`key`: the normalized URL, as `stats_block_detail` returns it). `current` marks the site / page in front, whose row ticks. Only tab time counts: none for alias, private or "no extension data" time. `pages` is filled only while the dashboard shows Detailed: it calls `live_set_detail(on)` when the level changes (and `false` when it unmounts; a new window starts without pages). The UI adds a row's live time to its stored time under the same rule as the totals (stored up to `settled_ms` + live; while a list's re-query after a flush is in flight it keeps the last live event that fitted it), without re-sorting. The popup (`get_status` every second while it is open) and the overlay's site line already count stored + live site time (`stats::site_today`), so they tick with seconds when "Show seconds" is on.
  - `live_now` returns the `live` payload at once, or `null`. The dashboard asks for it when the window opens, gets the focus or becomes visible, so the time not yet saved shows without waiting for the next event.
  - The dashboard shows stats queried with `until_ms = settled_ms` plus `days`. It re-queries only when `settled_ms` moves (each 10 s flush, or when pending time starts or ends) and keeps the last combined result while a re-query is in flight, so nothing is counted twice or dropped. A past range (ending at or before `settled_ms`) is queried without `until_ms` and never re-queried for it. Without events for 5 s the dashboard polls every 10 s without `until_ms`. Used time shown live includes pending time, as its own greyed part.
- Errors are a serialized `{code, message}` enum; codes `invalid_argument`, `module_off` (the command belongs to a module that is off), `db`, `internal`. Messages never contain titles, URLs or patterns. The TS wrappers reject with an `ApiError` carrying the code.
