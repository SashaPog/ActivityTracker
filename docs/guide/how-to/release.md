# Cut a release

```admonish abstract title="In short"
- A release is a file that anyone can install, today or in a year.
- Version, changelog, checks, build, checklist, commit, copy. In this order.
- A finished installer is never built again or replaced. A mistake gets a new version.
- The binding list is `docs/RELEASE.md`. This page explains it.
```

## The steps

1. **Everything is committed**, the tasks are ticked.

2. **Set the version in four places.** Versions are `0.<phase>.<number>`.

   | File | For |
   | --- | --- |
   | `Cargo.toml` | All Rust crates |
   | `app/src-tauri/tauri.conf.json` | The installer |
   | `app/package.json` | The user interface |
   | `browser-extension/manifest.json` | The extension |

   Then `cargo build --workspace`, so that `Cargo.lock` follows.

3. **Changelog.** `## Unreleased` becomes `## 0.5.2 (date)`. Read it like somebody who doesn't know the code: what is new **for me**, what do I have to do?

4. **`pnpm check:all`.** If a library changed, `pnpm licenses:update` first.

5. **Build**, in `app/`:

   ```text
   pnpm tauri build
   ```

   The result is in `target/release/bundle/nsis/`.

6. **`pnpm release:check`** and the checklist below.

7. **Commit and tag:** `git tag v0.5.2`. Only the owner pushes.

8. **Copy the installer** to `releases/0.5.2/`. If there already is one: stop.

```admonish question title="Why not just build it again?"
The same version would exist twice with different content. If somebody reports a mistake, nobody would know which of the two they have. And the upgrade test needs the real old installers.
```

## What the checklist asks

| Question | Why |
| --- | --- |
| Is nothing from this PC in it? | Paths and names of the developer don't belong into other people's programs |
| Does it install without admin rights? | Many people don't have them |
| Does an empty start look good? | New users see only that |
| Can **every** old version upgrade? | Somebody always skipped three |
| Is the extension explained? | It can't be installed automatically |

`release:check` answers the first by itself: it searches the finished files.

Points that nobody could check are reported as **not checked**. That isn't a disgrace, hiding it is.

## Example: what an upgrade does

0.5.0 is installed, with the tables at version 2. The setup of 0.5.1 runs over it:

1. Setup replaces the program. The data lies in another folder and isn't touched.
2. At the first start the app sees: last opened by 0.5.0.
3. It copies the database to `backups\tracker-0.5.0-….db`.
4. Step 3 of the tables runs.
5. Tracking begins. The old totals are the same as before.
6. The extension still has the old code until somebody presses ↻. The settings page says so.

```admonish warning title="Watch out"
Set the version **before** you build. Otherwise the new installer has the old name, and in the worst case lies over the old one.
```

## Read next

- [Backups and upgrades](../features/backups.md)
- [Tools and checks](../modules/tools.md)
