# Where to find what

```admonish abstract title="In short"
- `crates/` holds the logic, in Rust. `app/` holds the program around it and the user interface.
- `native-host/` and `browser-extension/` connect the browser.
- `docs/` says what the app does and why.
- If you look for a behavior, start in `crates/`. If you look for how it is shown, start in `app/src/`.
```

## The folders

| Folder | Language | What is in it |
| --- | --- | --- |
| `crates/` | Rust | The logic, in eight parts. See [Eight crates and their walls](../big-picture/crates.md) |
| `app/src-tauri/` | Rust | The program: windows, tray, and the commands that the user interface can call |
| `app/src/` | TypeScript, React | Dashboard, settings and overlay |
| `app/scripts/` | JavaScript | What is behind the `pnpm` commands |
| `browser-extension/` | JavaScript | The extension for Chrome and its relatives |
| `native-host/` | Rust | A tiny program that passes messages from the browser to the app |
| `devtools/` | Rust | Helpers for development. Not part of a release |
| `quality/` | JSON | The list of old rule violations, which may only get shorter |
| `docs/` | Markdown | Spec, tasks, rules, and this guide |

`target/`, `node_modules/` and `dist/` hold generated files. You never edit those.

## "Where is…?"

| I look for… | Start at |
| --- | --- |
| when time becomes AFK | `crates/tracker-engine/src/collector/idle_judge.rs` |
| what a segment is | `crates/tracker-base/src/model/segment.rs` |
| how the window in front is read | `crates/tracker-win/src/window.rs` |
| which tab a browser window shows | `crates/tracker-browser/src/tabs.rs` |
| the database tables | `crates/tracker-store/src/migrations/` |
| what counts as used time | `crates/tracker-stats/src/counted.rs` |
| what happens at program start | `app/src-tauri/src/boot/steps.rs`, the list `steps` |
| the dashboard page | `app/src/dashboard/Dashboard.tsx` |
| colors and sizes | `app/src/styles/tokens.css` |

## Signs in the comments

- `SPEC §4.3` points to a section of the specification. The table at the top of `docs/SPEC.md` says which file has it.
- `task 3.5.1` points to `docs/TASKS.md`: why this code was written.
- `AUDIT C14` or just `C14` is a known problem in `docs/AUDIT.md`.

```admonish info title="Planned"
The next refactor steps sort the commands in `app/src-tauri/` and the cards and pages in `app/src/` by module.
```

## Read next

- [Reading Rust: values](rust-values.md)
- [The parts](../big-picture/parts.md)
