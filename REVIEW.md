# Review notes: after task 3.4

From the owner. Read this whole file, then:

1. For each item in **Fix now**, check whether it is really a problem. If yes, fix it with tests. If not, say why.
2. Do **Design system** before any further UI work.
3. Add every item in **Later** to `docs/TASKS.md` in the phase given, with a "Done when" check. Do not implement them now.
4. Do not change anything listed under **Expected**.
5. Update `docs/SPEC.md` where behavior changes. Commit after each finished item (fmt, clippy, tests green).
6. At the end, report: what you fixed, what you found was fine, what you added to TASKS.md, and anything that needs my decision or a manual check.

## Expected (no change)

- The dashboard has no styling yet (the design system comes next).
- Intermediate and Detailed are disabled (phase 7).
- Timeline, Reports, Categories, Privacy and Settings are greyed out (later phases).
- Block totals differ from "Used" by about a minute (rounding).
- Two tracker copies running at once can create overlapping rows. The single-instance guard stays planned in 3.6; no earlier fix.

## Fix now

1. **Games shows 0 s.** I played Aion 2 (`aion2.exe`) tonight and it landed in Apps. Add game detection now (don't wait for 5.5):
   - auto-detect exes under Steam / Epic / GOG / Battle.net / other launcher library folders;
   - a manual override to mark any app as game / browser / app (simple storage now; the Settings UI comes later);
   - mark `aion2.exe` as a game.
2. **Browser shows only 1 min.** Check which browser exes I used today and that all of them are in the browser list.
3. **Day boundary.** At 02:00 on Dec 9 the picker shows Dec 8. If that is `day_start_hour`, show it in the UI (e.g. "day starts at 04:00") so it doesn't look like a bug.
4. **"Desktop" counts as used time in Apps.** Time with no app (desktop/shell) should not count as used. Show it separately or treat it as idle.
5. **Log timestamps.** A log line says 00:03:39, but logging was added after ~00:55. Check UTC vs local. Write local time with offset, e.g. `2026-12-09T01:03:39+02:00`.
6. **Synthetic input diagnostics.** The log showed `synthetic input detected exe="rustrover64.exe"`. I have a Razer mouse (Synapse) but no macros or remaps, and I don't want to test this by hand. Instead:
   - log a per-minute count of synthetic events per exe (only when > 0);
   - log when a segment turns AFK while synthetic input was seen in the last minute.
   I'll use the PC normally. Later, I'll ask you to read the log and tell me if it is a real problem.
7. **Elevated windows.** It's unknown whether Raw Input from an elevated (admin) foreground window reaches the tracker. If it doesn't, that time wrongly becomes AFK. Prepare a manual check for me. If it fails, fall back to `GetLastInputInfo` while an elevated window is in front, and log that.
8. **Git rules.** Make sure `CLAUDE.md` has a Git section: commit after every finished task once build, clippy and tests pass; never leave files untracked (including `proptest-regressions/`); no push unless asked; commit before risky edits (scripts that rewrite files).

## Design system (do now, before more UI)

Mockups are in `docs/design/`: `design-compact.html`, `design-detailed.html` (and `compact.png` if present). The .html files come from another design tool and use its own template runtime. Ignore `<x-dc>`, `<sc-for>`, `{{...}}` and the script block. Read them only for the visual design.

Tokens (dark theme by default):

| Token | Value |
| --- | --- |
| background | `#0f1115` |
| sidebar | `#13161c` |
| card | `#171a21`, 1px border `#232733` |
| raised / selected control | `#262c3a` |
| text | `#e8eaef` |
| muted text | `#9aa1ad` |
| accent | `#5b8cff` |
| state: active | `#5b8cff` |
| state: passive | `#2dd4bf` |
| state: AFK | `#f5a524` |
| state: away | `#3a404d` |
| radius | 16px cards, 10px controls |
| fonts | Space Grotesk (headings, big numbers), Inter (body) |

Layout: left sidebar nav; header with title + date, a Day/Week/Month segmented control, ◀ ▶, and a Compact/Intermediate/Detailed segmented control; summary card (big used time, stacked state bar, legend; away shown separately); Browser / Games / Apps cards; day timeline strip colored by state.

Task: put the tokens in CSS variables, document them in `docs/DESIGN.md`, restyle the current Compact dashboard to match. All later UI tasks must use these tokens. Keep existing functionality. Elements in the mockups that belong to future tasks (the "Now" live bar, YouTube videos per site, game sessions, aliases) are **not** built now.

## Later (add to TASKS.md)

- **Phase 3, after the dashboard: live UI updates.** DB writes stay every 10 s. The core emits a small event every second with the open segment and pending buffer (app, state, duration so far), privacy-filtered like the tray sample. The UI adds it on top of the DB stats, with no full re-query per second, and sends no events while the window is closed. Show tentative time during idle as "pending" (greyed), so the retroactive AFK rollback doesn't look like a bug. This is the "Now" bar in the mockup.
- **Phase 4: check URL normalization** keeps YouTube's `v=` (and similar per-item parameters) so each video is its own entry in Detailed mode.
- **Phase 4, open question: Firefox.** The plan registers only Chromium browsers. Ask me whether Firefox support is needed before starting phase 4.
- **Phase 7: YouTube genre.** The extension reads the video genre from the page (e.g. "Music") and sends it with the tab. Category rules can match on it, so music videos go to Music automatically.
- **Phase 7 or settings: "trust synthetic input"** setting / per-app exception list (remote desktop tools, on-screen keyboard), as already noted in SPEC §2.2.1.
- **Phase 2 follow-up: clock jump after a system event.** If the wall clock jumps back after a system event but before the first heartbeat, it isn't detected. First confirm whether Rust's monotonic clock on Windows counts during sleep, then decide.
- **After phase 7: polish phase.** Animations, empty states ("no data yet"), loading states, fine-tuning against real data.
- **Phase 8 ideas: background analytics.** Combinations ("during CS2 you mostly watch YouTube"), background time by site and title, and a separate "Background" block with compact and detailed modes.
