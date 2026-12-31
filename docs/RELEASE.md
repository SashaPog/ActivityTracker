# Release steps

Prod is the installed app used daily (identifier `com.hourprint.app`);
dev is `pnpm tauri dev` (`com.hourprint.app.dev`). See SPEC §0 and
§10.1. A prod release is cut at the end of each phase.

**Every release must be shareable:** it may be given to anyone at any time,
and others already run older ones. So step 6 below is part of every release.

## Cut a release

1. Finish the phase's tasks; `git status` is clean on `master`.
2. Pick the version `0.<phase>.<n>` and set it in all four places:
   `Cargo.toml` (`workspace.package`, for all crates),
   `app/src-tauri/tauri.conf.json` (`version`), `app/package.json` and
   `browser-extension/manifest.json`. Run
   `cargo build --workspace` so `Cargo.lock` follows.
3. Rename `## Unreleased` in `CHANGELOG.md` to `## <version> (<date>)` and
   check its lines.
4. Run `pnpm check:all` (it includes `pnpm licenses:check`). If a
   dependency changed, run `pnpm licenses:update` and commit the result (it
   needs `cargo install --locked cargo-about --features cli`).
5. Build the installer from `app/`: `pnpm tauri build`. It builds
   `native-host` (release) first and bundles it and `browser-extension/`
   with the app (`tauri.bundle.conf.json`). It cuts build paths from the
   programs and links the C runtime into `native-host.exe`. It writes
   `target/release/bundle/nsis/Hourprint_<version>_x64-setup.exe`.
   Never build before step 2: the file would carry the last release's name.
6. Run `pnpm release:check` and the "Shareable release" checklist below.
7. Commit (`<task>: release <version>`) and tag: `git tag v<version>`.
   The owner pushes both: `git push origin master --tags`.
8. Copy the installer to `releases/<version>/` (gitignored, outside
   `target/`). **Never overwrite or rebuild a released installer:** if the
   folder has one already, stop; a fix gets a new version. The upgrade checks
   use the installers from there.
9. Install: run the setup exe (per-user, no admin). The app's first start
   on the new version backs up the database to
   `%LOCALAPPDATA%\com.hourprint.app\backups\` before migrating.

## Shareable release (every release)

Steps 2–5 need a Windows account that never had the app: Windows Sandbox, a
virtual machine or a temporary standard user, never the owner's own account.

1. `pnpm release:check` passes: one version everywhere, no path, user or PC
   name of this PC in the shipped files, no C runtime a fresh Windows lacks,
   the prod extension, the licenses of everything shipped.
2. **Clean install** without admin rights: the setup asks for nothing, the app
   starts, `logs\tracker.log` has no `ERROR` or `WARN`, "Start with Windows"
   is on, the native host is registered.
3. **First run:** the dashboard and every Settings page look intentional with
   an empty database and no extension; no error text.
4. **Upgrade** from the previous release **and** from the oldest one (0.3.0):
   install it, let it record, install the new one over it. All old segments
   are still there, `backups\` has a `tracker-<old version>-…` file,
   "Start with Windows" is as it was.
5. **Extension:** Settings → Tracking explains the setup; following only that
   text connects a browser. After an upgrade with the old extension still
   running, the page asks to reload it.
6. `CHANGELOG.md` says what a user has to do after the update.

Starting the app needs a real sign-in as the test user. Never start it as
another user from the owner's desktop (`runas`): it would share the running
prod app's single-instance lock and record the owner's screen. The silent
setup (`/S`) is safe there: it does not start the app.

### Results

**0.8.2** (Jan 1, 2027): the three things the owner found in 0.8.1 on prod
(P.4.10); migration 014. No change to the installer.

| Check | Result |
|---|---|
| `check:all`, 1 `release:check` | passed |
| the owner's checks in dev | passed (owner, Jan 1) |
| 4 migration from schema 13, on the dev data | passed: the backup of before against the database of now: all 22,091 rows and the names of the other apps unchanged, the own row renamed, integrity ok |
| 2, 3, 5 fresh account | not repeated since 0.8.0 |
| 4 setup over an installed older release | **not checked** |
| 6 CHANGELOG | passed |
| full `pnpm perf run` | **not run** |

**0.8.1** (Dec 31, 2026): fixes of what the check of 0.8.0 on the laptop found; no
migration.

| Check | Result |
|---|---|
| `check:all`, 1 `release:check` | passed |
| "Start with Windows" after a reinstall, on and off | the installer's own test passed (`release:check`); in the installed app: **not checked** |
| 2, 3, 5 fresh account | not repeated since 0.8.0 |
| 4 setup over 0.8.0 | **not checked**: the short check on the laptop (`docs/CLEAN-PC.md`) is skipped for now (owner, Jan 1, 2027) |
| 6 CHANGELOG | passed |
| full `pnpm perf run` | **not run** |

**0.8.0** (Dec 31, 2026): checked on the owner's laptop, which never had the app
(`docs/CLEAN-PC.md`; Windows 11 25H2, UAC on, nothing ran elevated). The polish (P.1–P.8) and the
new name; migrations 011–013.

| Check | Result |
|---|---|
| `check:all`, 1 `release:check` | passed |
| the owner's checks in dev, also the move of the dev data to the new folder | passed (owner, Dec 31) |
| 2 clean install, sign-out and sign-in | passed; no `WARN` or `ERROR` in any log |
| 3 first run | every screen opens in both themes; **two small faults** (P.4.9) |
| 5 extension setup text | passed in Chrome; ↻ after an update from Activity Tracker fails, as the folder moved: now in the README |
| 8 a program run as administrator | passed: stays Active, has its name |
| 4 backups of dev databases last written by 0.6.0 and 0.7.0 builds (schema 10 and 12), opened by the 0.8.0 code | passed: migrated to schema 13, integrity ok, every column of every segment unchanged, backup made |
| 4 the move from the old data folder, by a release build with its own identifier on a copy of the dev data | passed: all rows, salt and backups there, the old folder gone |
| 4 setup over an installed Activity Tracker, "Start with Windows" | passed from 0.3.0 and from 0.7.0, with the old app running: every old row kept, backup made, nothing left of the old name |
| uninstall, with and without "Delete the application data", browser open | passed; installed again after "without", "Start with Windows" was off (P.4.9) |
| Windows 10, the SmartScreen texts, a PC without WebView2, an account without administrator rights | **not checked** |
| 4 databases recorded by 0.3.1 to 0.5.4 | **not checked** |
| 6 CHANGELOG | passed |
| full `pnpm perf run` | **not run** |

**0.7.0** (Dec 31, 2026): **not checked on a fresh account.** Phase 7
(categories, timeline, reports) and the owner's rechecks; migrations 005–010.

| Check | Result |
|---|---|
| `check:all`, 1 `release:check` | passed |
| the owner's test list in dev | passed (owner, Dec 31) |
| long run with a game (`docs/PERF.md`) | passed; before the last changes to the history search |
| 2 fresh account, 5 extension setup text | **not checked** |
| 3 first run | a release build with an empty data folder starts, no errors of its own in the log; the six screens in the design (`?empty`) show no error; in the installed app: **not checked** |
| 4 copies of databases of 0.5.0, 0.5.1, 0.5.4 and 0.6.0, opened by a release build with its own identifier | passed for all four: migrated to schema 10, integrity ok, every old column of every segment unchanged, every activity has its category resolved, the backup equals the old database. In the log only the pipe and hotkey that the running dev app held, and the native host this build lacks. Totals were not compared: their meaning changed (used time) |
| 4 setup over an installed older release, "Start with Windows" | passed on the owner's prod, 0.6.0 → 0.7.0 (Dec 31): all 22,550 old rows unchanged, backup made, autostart entry still on, log without errors or warnings. The start after a sign-in and an upgrade from 0.3.0: **not checked** |
| 4 databases recorded by 0.3.0 to 0.4.1 | **not checked:** none are left |
| 6 CHANGELOG | passed |
| full `pnpm perf run` | **not run** |

**0.6.0** (Dec 26, 2026): **not checked on a fresh account.** Phase 6
(privacy), the new look and the F.1 fixes; migration 004.

| Check | Result |
|---|---|
| `check:all`, 1 `release:check` | passed |
| 2 fresh account, 3 first run, 5 extension setup text | **not checked** |
| 4 copy of a 0.5.4 database, and the same with the schema of 0.5.0, opened by the 0.6.0 code | passed: 18 days, 14 989 rows; every day's totals and every old column of every row equal to what 0.5.4's own code gives |
| 4 copy of a 0.5.4 database, opened by a release build with its own identifier | passed: backup made, migrated to schema 4, integrity ok. In the log only the pipe and hotkey that the running dev app held |
| 4 setup over an installed older release, "Start with Windows" | **not checked:** on the owner's prod, waits for the owner |
| 4 databases recorded by 0.3.0 | **not checked:** none are left |
| 6 CHANGELOG | passed |
| full `pnpm perf run` | **not run** |

The release build for check 4 takes the dev native host name, so it rewrites
where the dev extension's host points; the next `pnpm tauri dev` sets it back.

**0.5.4** (Dec 24, 2026): **not checked on a fresh account.** Overlay fixes
only, no migration and no change to the installer.

| Check | Result |
|---|---|
| `check:all`, 1 `release:check` | passed |
| the two overlay fixes, in dev | passed (owner, Dec 24) |
| 2 fresh account, 3 first run, 5 extension setup text | **not checked** |
| 4 databases and setup over an older release | **not checked** (schema unchanged); on the owner's prod: waits for the owner |
| 6 CHANGELOG | passed |
| full `pnpm perf run` | **not run** |

**0.5.3** (Dec 24, 2026): **not checked on a fresh account.** Fixes only, no
migration and no change to the installer since 0.5.2.

| Check | Result |
|---|---|
| `check:all`, 1 `release:check` | passed |
| 2 fresh account, 3 first run, 5 extension setup text | **not checked** |
| 4 databases and setup over an older release | **not checked** (schema unchanged); on the owner's prod: waits for the owner |
| 6 CHANGELOG | passed |
| full `pnpm perf run` | **not run** |

**0.5.2** (Dec 23, 2026): **not checked on a fresh account.**

| Check | Result |
|---|---|
| 1 `release:check` | passed |
| 2 install, uninstall, autostart and native host on a fresh account | **not checked**, deferred until sharing |
| 3 first run | a release build with an empty data folder starts, log without errors or warnings; the screens: **not checked** |
| 4 databases from 0.5.0 (schema 2) and 0.5.1 (schema 3), opened by a release build of 0.5.2 with its own identifier | passed: backup made and equal to the old database, no segment row changed, totals and blocks of every past day equal to what the old version's own code gives. A third copy, named 0.5.0 but already at schema 3, passed too |
| 4 databases recorded by 0.3.0 to 0.4.1 | **not checked:** none are left. They have the schema of 0.5.0 (the same two migrations) |
| 4 setup over an installed older release | on the owner's prod, 0.5.1 → 0.5.2: passed (owner, Dec 23); from 0.3.0: **not checked** |
| 4 "Start with Windows" as it was (F.1.2) | passed: the installer's own test, on and off (`release:check`), and on the owner's prod (owner, Dec 23) |
| 5 setup text followed in a browser, reload reminder | **not checked** as a first setup; the owner reloaded the extension and it works |
| every module off and on in the installed app | passed (owner, Dec 23) |
| full `pnpm perf run` against 0.5.1 (`docs/PERF.md`) | passed, run after the install: nothing over the limits |
| 6 CHANGELOG | passed |
| 0.5.0 next to the new code for some hours | passed: Dec 23, 14:22–17:29, 100 rows each; totals by state, app and site equal, apart from 1 s that moved between two apps. No away time in the run |

**0.5.1** (Dec 13, 2026): **not checked on a fresh account,** as 0.5.0. The app
was checked as a release build with its own data folder, not as the installed
app.

| Check | Result |
|---|---|
| 1 `release:check` | passed |
| 2 install, uninstall, autostart and native host on a fresh account | **not checked**, deferred until sharing |
| 3 first run | starts with no data, log without errors; the screens with an empty database: **not checked** again |
| 4 databases recorded by 0.3.0, 0.3.1, 0.4.0, 0.4.1 and 0.5.0, opened by the 0.5.1 app | passed for all five: backup made and equal to the old database, every old row unchanged, totals and blocks of every past day equal to what the old version's own code gives |
| 4 setup over an installed older release | **not checked**; on the owner's prod from 0.5.0 |
| 5 setup text followed in a browser, reload reminder | **needs manual check** |
| 6 CHANGELOG | passed |
| dev next to prod for a few hours | **not done**: the owner installed 0.5.1 first and has used it daily for about a week (Dec 22). Dev has the same collector as 0.5.1 since, so it would compare the code with itself; moved to 0.5.2 |

**0.5.0** (Dec 12, 2026): **not checked on a fresh account.** The installer ran
under a temporary standard user (deleted afterwards), but the app was not
started there. Owner's decision: the first start on a fresh account, Windows
10, SmartScreen and antivirus are deferred until a release is actually shared;
the real 0.4.1 → 0.5.0 upgrade and the passive cap are checked on the owner's prod.

| Check | Result |
|---|---|
| 1 `release:check`, also on the files inside the setup exe | passed |
| 2 silent install without admin rights, uninstall | passed |
| 2 first start, log, autostart on and after sign-in, native host | **not checked**, deferred until sharing |
| 3 first run | screens rendered with empty made-up data: passed; in the installed app: **not checked**, deferred until sharing |
| 4 setup over 0.4.1 and 0.3.0 | passed: files replaced, stand-in data and autostart entry untouched |
| 4 database made by the 0.4.1 and 0.3.0 code, opened by the 0.5.0 code | passed: backup made, all rows equal |
| 4 installed app upgraded with its own recorded data | 0.4.1: **open**, on the owner's prod; 0.3.0: not checked |
| 5 setup text followed in a browser, reload reminder | **needs manual check** |
| 6 CHANGELOG | passed |

Not covered: a PC without WebView2 or the Visual C++ runtime (this PC has
both), Windows 10, SmartScreen and antivirus (task P.4). The 0.4.1 setup used
was rebuilt from the tag `v0.4.1`.

## Update

Run the new setup exe over the installed app. Quit the app from the tray
first, or let the installer close it. Data stays in
`%LOCALAPPDATA%\com.hourprint.app\`.

## Browser extension (prod, since 0.4.0)

The installer puts the prod extension next to the app:
`%LOCALAPPDATA%\Hourprint\browser-extension\` (Settings → Tracking
shows the path).

- **First install:** in Chrome open `chrome://extensions`, turn on
  Developer mode, "Load unpacked" → that folder. The app registers the
  native host itself on every start.
- **Each Chrome profile** needs its own "Load unpacked" to see its sites
  (a profile without it counts as "No site data"). To count incognito
  windows as Private time, open the extension's Details and turn on
  "Allow in Incognito" (in each profile). Settings → Tracking shows the
  number of connected profiles and whether it is on.
- **After each update:** the installer replaces the folder; click reload
  (↻) on "Hourprint" in `chrome://extensions`. Pages already open
  need no reload (SPEC §4.2.1). Settings → Tracking shows a reminder while
  the extension is of another version.
- **"Read and change all your data on all websites"** (since 0.5.0): Chrome
  lists this access because the extension looks on every page for a playing
  video. It sends only yes or no about that, and only to the app.

## Dev and prod side by side (SPEC §7.1)

Both extensions can be loaded in the same Chrome at once: prod from the
installed folder, dev from the repo (`pnpm ext:dev`, then "Load unpacked" →
`browser-extension-dev\`, named "Hourprint DEV", with a "DEV" badge
on its toolbar icon). They have
different IDs and host names, so each reaches only its own tracker and DB.

`pnpm tauri dev` writes `browser-extension-dev\` on every start and says when
it changed; then click reload (↻) on "Hourprint DEV" in
`chrome://extensions`. After editing `browser-extension/` while dev runs,
run `pnpm ext:dev` and reload it.

**Check** (after a release, and after changing §7.1): both extensions
loaded, the installed app and `pnpm tauri dev` running; browse a few
sites; each popup shows its own tracker's numbers (the DEV one matches the
dev dashboard); quit dev: prod keeps working and the DEV popup shows that
its tracker is not running, without errors in `chrome://extensions`.

## Post-release checks (on prod data)

- **Every release:** "Start with Windows" still on (Settings → General)
  and the app is in the tray after a sign-out / sign-in; the dev and prod
  side-by-side check above.
- **0.5.0:** the passive cap (owner, open from 5.4): set Settings → Tracking →
  "Passive limit" to 1 h and leave a video playing without input: after 1 h
  the time turns AFK, the first hour stays Passive. Set it back to 3 h.
- **0.4.0:** Detailed lists with more than 100 rows (e.g. Apps window
  titles or a site's pages over a month): "Show 20 more" keeps working past
  100 and stops at the end (limit 500 per request).

## Restore a backup (going back a version)

Migrations are forward-only, so an older version cannot open a newer DB.

1. Quit the app (tray → Quit).
2. In `%LOCALAPPDATA%\com.hourprint.app\`, move `tracker.db`,
   `tracker.db-wal` and `tracker.db-shm` aside.
3. Copy the backup you want from `backups\` to `tracker.db`. The name says
   the version that last wrote it: `tracker-<version>-<UTC time>.db`.
4. Install that version (or a later one) and start it.

Up to 0.7.0 the app was called Activity Tracker and its folder was
`com.activitytracker.app`: for one of those versions, copy the backup there.

Time tracked after the backup was made is not in it.

## Dev on real data

`pnpm db:copy-prod` (from `app/`, with the dev app quit) copies the prod DB
into the dev data dir. Prod is only read; the previous dev DB is backed up
to the dev `backups\` first.

## Antivirus check (before sharing, task P.4)

1. Microsoft Defender on this PC: scan copies of the installer and of the files
   in it, in a folder that is **not excluded** (the project folder is).
2. VirusTotal: only the finished installer (allowed by the owner, Dec 31); the
   file goes to other companies.

Results, by version:

- **0.8.1** (Jan 1, 2027): Defender found nothing in copies of the installer and of
  the files in it, outside the excluded folder. VirusTotal: not done. SHA-256:
  `1a73caf8c12b5816f9136338a56d9e50a1c6e350da0d0f2bb1321113b89d29c6`.
- **0.8.0** (Dec 31, 2026): Defender (signatures 1.469.53.0) found nothing in the
  installer, `hourprint.exe` and `native-host.exe`, scanned as copies outside
  the excluded project folder, with the cloud on. VirusTotal: **2 of 69**,
  Microsoft (`Trojan:Win32/Wacatac.B!ml`) and SecureAge (`Malicious`, no name).
  `!ml` is a guess of a model, not a known virus; the sandboxes that were done
  found nothing. Left as it is (owner, Dec 31): not reported to Microsoft. SHA-256 of the installer:
  `aebdcea92966694641bbabfe870f68c7f412aef50dd3007e1501d13466a8dc9b`.
