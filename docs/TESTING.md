# Testing

The test plan (task T.1). It follows the features in the guide
(`docs/guide/features/`). What the app must do is in `docs/SPEC.md`; if a check
here and the spec disagree, the spec is right.

## How the app is tested

| Level | What it proves | Run by |
| --- | --- | --- |
| Rust tests | rules of time, privacy, storage, statistics, with a fake clock and an in-memory database | `pnpm check:all` |
| Recorded days | whole days give the same rows as before a change | `pnpm check:all` |
| Interface tests | what the dashboard, settings and extension popup make of their data | `pnpm check:all` |
| Release checks | version, shipped files, the installer keeping autostart | `pnpm release:check` |
| Measurements | memory, CPU, query times (`docs/PERF.md`) | `pnpm perf run` |
| **Manual checklist** (below) | what needs a real Windows, browser, game and person | the owner |
| Long runs (below) | nothing drifts or grows over hours | the owner uses the PC, Claude reads the results |

Automatic tests can't see what Windows and the browser really report. The
manual checklist is for that.

## Manual checklist

**How to use it.** Each part stands alone: do them in any order, on any day.
Mark a line `[x]` if it did what "Expected" says. If not, write under it what
you saw and about what time. Every problem goes to F.1.

**Before you start**

- Use the installed app. Keep the dashboard on *Today*, *Detailed*, to see rows.
- To wait less, set the limits in *Settings → Tracking* to 30 s or 1 min for
  parts A and B. **Note your values first and put them back.**
- "Don't touch" means mouse, keyboard and gamepad.
- What you test is really recorded. That is fine: it is a few minutes.

### A. AFK and passive

- [ ] **A1** In an editor, don't touch anything past the limit. *Expected:* the
  time is AFK from your **last input**, not from when the limit was reached.
- [ ] **A2** Move the mouse. *Expected:* active again within a second.
- [ ] **A3** Play a YouTube video with sound, don't touch past the browser limit.
  *Expected:* passive, not AFK.
- [ ] **A4** Same, the video muted and large on the page. *Expected:* passive.
- [ ] **A5** Same, the video paused in fullscreen. *Expected:* AFK.
- [ ] **A6** Join or start a voice call (or a recorder), don't touch. *Expected:*
  passive.
- [ ] **A7** A game, don't touch for over its limit, game sound playing.
  *Expected:* AFK (sound doesn't count in games).
- [ ] **A8** The same in a call. *Expected:* passive.
- [ ] **A9** A video on the second monitor, the editor in front, don't touch.
  *Expected:* the editor's time is passive; the video is under *Watched*.
- [ ] **A10** A gamepad only, no mouse or keyboard, past the limit. *Expected:*
  active. Then leave it lying still: AFK.
- [ ] **A11** For one app set its own limit, then press *Reset*. *Expected:* the
  app follows that limit, then the limit of its kind again.

### B. Away, pause, clock

- [ ] **B1** Win+L for 2 minutes. *Expected:* *Away*, not part of used time; the
  time before the lock stays active.
- [ ] **B2** Put the PC to sleep for 5 minutes and wake it. *Expected:* away from
  sleep to unlock, no active time in between.
- [ ] **B3** Shut down, start again later, sign in. *Expected:* away or "No
  data" for the off time; the app starts by itself in the tray.
- [ ] **B4** Tray → *Pause* → *15 min*. *Expected:* grey icon with the time left; the
  dashboard and the popup say paused; "No data" for that time.
- [ ] **B5** *Resume* early. *Expected:* recording again at once, active.
- [ ] **B6** *Pause* → *Until resumed*, quit the app, start it. *Expected:* still
  paused, and the dashboard shows no errors.
- [ ] **B7** Set the Windows clock **forward** 1 hour, wait 2 minutes, set it
  back with "Set time automatically". *Expected:* no error, no day over 24 h;
  recording goes on at once, and the 2 minutes are at their real time, with no
  hole and nothing in the future.
- [x] **B8** Set the clock forward 1 hour, wait 2 minutes, quit the app, set the
  clock back, start the app. *Expected:* the dashboard says nothing is being
  recorded and until when, and so does the tray's tooltip. *Record again now* →
  *Remove and record*: the message goes, recording goes on, and
  `backups` holds a new file with `clock` in its name. (Do it on dev.)

### C. Browser

- [ ] **C1** Switch between three tabs. *Expected:* each site gets its own time,
  switches are off by about a second at most.
- [ ] **C2** Open a YouTube video by a `youtu.be` link and by a normal one.
  *Expected:* one page, not two.
- [ ] **C3** An incognito window with the extension allowed there. *Expected:*
  "Private time": no address, no title.
- [ ] **C4** `chrome://settings` and a local PDF file. *Expected:* browser pages
  without a file name or path.
- [ ] **C5** A second browser, or a second profile, with the extension.
  *Expected:* each tab counts, with its own site.
- [ ] **C6** Click the extension's icon. *Expected:* the site, its time today and
  your total, ticking.
- [ ] **C7** Quit the app, click the icon; start the app. *Expected:* the popup
  says the app isn't running, then connects again by itself.
- [ ] **C8** Music in one tab, work in another program. *Expected:* *Listened*
  grows; used time doesn't count it twice.

### D. Dashboard

- [ ] **D1** *Today*, *Week*, *Month*, and a step back and forward in each.
  *Expected:* the blocks add up to *Used time* everywhere.
- [ ] **D2** *Compact* and *Detailed*; open a site to its pages and an app to its
  window titles. *Expected:* the rows add up to their parent.
- [ ] **D3** The day strip: point at a short bar. *Expected:* exact times and
  state. *Whole day* and *Active hours* both look right.
- [ ] **D4** Only the keyboard: Tab to the strip, then the arrow keys.
  *Expected:* the same details as with the mouse.
- [ ] **D5** Leave the dashboard open for 5 minutes. *Expected:* today ticks each
  second, nothing jumps back.
- [ ] **D7** In *Detailed*, open the app in front to its window titles and, in
  an incognito tab, the Browser block. *Expected:* the row in front ticks each
  second, also one without a URL; after 15 s without input no row goes down.
- [ ] **D6** Just before and after 4 a.m., if you are up. *Expected:* the time
  before 4 belongs to yesterday.
- [x] **D8** Type a few lines in Notepad without saving. In *Detailed*, open
  Notepad. *Expected:* no rows that differ only by `*`; short ones are under
  "Other (N)", which opens. *Show as one row* removes the list, also after a
  restart; the **＋** in front of the row brings it back.
- [x] **D9** Press `Ctrl+Shift+O` a few times, with the dashboard open and
  closed. *Expected:* the overlay appears with its content almost at once, not
  after a second or two.

### E. Overlay

- [ ] **E1** Show it with the switch and with Ctrl+Shift+O. *Expected:* panels
  appear and go; clicks pass through them.
- [ ] **E2** *Move*, drag, *Done*; then *Move*, drag, *Cancel*. *Expected:* kept,
  then put back. No window title bar or buttons around the panels, in Move mode
  or after it.
- [ ] **E3** Each widget alone and together, each corner, opacity. *Expected:*
  stays on screen, readable, no title bar (also over a game).
- [ ] **E4** *Only show over games*. *Expected:* there over a borderless game,
  gone on the desktop.
- [ ] **E5** Session rule: leave an app for 2 minutes and return. *Expected:*
  "keep for 5 min" goes on; "restart on switch" starts anew.
- [ ] **E6** Unplug or switch off the second monitor with a panel on it.
  *Expected:* the panel comes to the main monitor by itself, within seconds.

### F. Settings, modules, tray

- [ ] **F1** Change a limit, quit, start. *Expected:* the value is kept.
- [ ] **F2** *Show seconds* on and off. *Expected:* the dashboard follows at once.
- [ ] **F3** *Settings → Modules*: switch each off and on. *Expected:* its cards
  and pages go and come; older days still show its data; no restart needed.
- [ ] **F4** Browser off. *Expected:* *Video* goes off and says why; the popup
  shows "Switched off"; browser time has no sites or titles. On again: it
  reconnects and *Video* returns.
- [ ] **F5** *Settings → Data* and *About*. *Expected:* path, size and version
  are right; the licenses open.
- [ ] **F6** Tray: tooltip, left click, right click menu. Close the dashboard.
  *Expected:* tracking goes on; only *Quit* ends it.
- [ ] **F7** Start the app while it runs. *Expected:* the dashboard of the
  running app opens, no second icon.

### G. Upgrade and other PCs

- [ ] **G1** At the next release: install over the old one. *Expected:* history
  there, a new file in `backups\`, "Start with Windows" as before.
- [ ] **G2** Before anyone else gets the app: the "Shareable release" list in
  `docs/RELEASE.md` on a fresh Windows account (P.4).

## Edge cases

Task T.1.3. Each has a test; all run in `pnpm check:all`.

| Case | What must hold | Tests |
| --- | --- | --- |
| Sleep and wake, also with a lost Windows message | away, no invented active time | `case11_…`, `clock_jump_after_resume_…`, `lock_sleep_resume_unlock_…`, the recorded days |
| Clock set forward and back | no overlapping rows, no day over 24 h | `case12_…`, `clock_jump_back_…`, `case15_main_segments_never_overlap` (random) |
| Damaged database at start | the app says so, changes nothing | `a_damaged_database_names_the_backups` |
| Full disk at start | the app says so, changes nothing | `a_failed_backup_is_an_error` |
| Full disk, or a failing write, while running | the app keeps running, no broken rows, and says so | `disk_full.rs`, `a_failed_write_loses_nothing_…` |
| Restart with the clock behind stored time | nothing written over it, the app says so and can remove what lies ahead | `ahead.rs` |
| Hundreds of tabs | only the front tab and the latest list are kept | `hundreds_of_tabs_…`, `a_list_of_tabs_is_cut_…` |
| Many browser profiles | each speaks only for its own windows | `each_of_many_profiles_…`, `two_profiles_pick_…` |
| Module switches at random moments | no crash, no overlap, earlier rows unchanged | `module_switches.rs` (random) |

What a full disk does: what can't be written while there is no room stays a
hole ("No data"), and the dashboard and the tray say that nothing is being saved
(F.1.5).

## Long runs

Task T.1.4. Several hours each, with the installed app, normal use and:

- a game with a gamepad and a voice call,
- videos and music, many tab and program switches,
- at least one lock and one sleep.

**Memory and CPU.** In `app/`, before you start: `pnpm longrun watch`. It reads
only the process counters, once a minute, until Ctrl+C. Note when you started
and stopped and what you did, roughly. The budgets (SPEC §0): under 50 MB with
the dashboard and overlay closed, near-zero CPU.

**Rows and log.** Afterwards, on copies only: `pnpm db:copy-prod` (quit the dev
app first; it replaces the dev database), a copy of prod's `logs\tracker.log`,
then `pnpm longrun check <db> <log> <start time>`. It lists overlaps, holes over
a minute, time per state, the log's warnings and errors and the samples. The
numbers go into `docs/PERF.md` next to those of R.15.1.
