# Release steps

Prod is the installed app used daily (identifier `com.activitytracker.app`);
dev is `pnpm tauri dev` (`com.activitytracker.app.dev`). See SPEC §0 and
§10.1. A prod release is cut at the end of each phase.

## Cut a release

1. Finish the phase's tasks; `git status` is clean on `master`.
2. Pick the version `0.<phase>.<n>` and set it in all six places:
   `app/src-tauri/tauri.conf.json` (`version`), `app/package.json`,
   `app/src-tauri/Cargo.toml`, `tracker-core/Cargo.toml`,
   `native-host/Cargo.toml` and `browser-extension/manifest.json`. Run
   `cargo build --workspace` so `Cargo.lock` follows.
3. Rename `## Unreleased` in `CHANGELOG.md` to `## <version> (<date>)` and
   check its lines.
4. Run all checks (CLAUDE.md "Commands").
5. Build the installer from `app/`: `pnpm tauri build`. It builds
   `native-host` (release) first and bundles it and `browser-extension/`
   with the app (`tauri.bundle.conf.json`). It writes
   `target/release/bundle/nsis/Activity Tracker_<version>_x64-setup.exe`.
6. Commit (`<task>: release <version>`) and tag: `git tag v<version>`.
7. Install: run the setup exe (per-user, no admin). The app's first start
   on the new version backs up the database to
   `%LOCALAPPDATA%\com.activitytracker.app\backups\` before migrating.

## Update

Run the new setup exe over the installed app. Quit the app from the tray
first, or let the installer close it. Data stays in
`%LOCALAPPDATA%\com.activitytracker.app\`.

## Restore a backup (going back a version)

Migrations are forward-only, so an older version cannot open a newer DB.

1. Quit the app (tray → Quit).
2. In `%LOCALAPPDATA%\com.activitytracker.app\`, move `tracker.db`,
   `tracker.db-wal` and `tracker.db-shm` aside.
3. Copy the backup you want from `backups\` to `tracker.db`. The name says
   the version that last wrote it: `tracker-<version>-<UTC time>.db`.
4. Install that version (or a later one) and start it.

Time tracked after the backup was made is not in it.

## Dev on real data

`pnpm db:copy-prod` (from `app/`, with the dev app quit) copies the prod DB
into the dev data dir. Prod is only read; the previous dev DB is backed up
to the dev `backups\` first.

## Antivirus check (before sharing, task P.4)

Not done yet. Record the result here.
