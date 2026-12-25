# The shell: app/src-tauri

```admonish abstract title="In short"
- The program itself. It starts everything and plugs the crates together.
- It owns the windows, the tray, the shortcut and the commands for the user interface.
- It calculates nothing: each command checks its input, asks a crate and passes on the answer.
- It is the only place that knows all parts.
```

## What is in it

| File | Job |
| --- | --- |
| `lib.rs`, `boot.rs`, `boot/steps.rs` | Start and end; the start is a list of named steps |
| `sources.rs` | Plugs sources and stages into the engine |
| `tracker.rs` | The running tracker and its database connections |
| `modules.rs` | The switches of the modules |
| `handler.rs`, `command_table.rs` (tests), `commands/` | What the user interface may ask |
| `live.rs` | Sends the live time to the open windows, every second |
| `overlay.rs`, `overlay/` | Opens and places the panels |
| `tray.rs`, `tracking.rs` | Icon, menu, pause |
| `settings.rs` | The lists of settings of all crates, put together |
| `browser.rs`, `autostart.rs`, `startup.rs` | Extension, start with Windows, errors at the start |

## A command, line by line

`app/src-tauri/src/commands.rs`:

```rust
async fn query<T: Send + 'static>(
    app: AppHandle,
    run: impl FnOnce(&Connection) -> CmdResult<T> + Send + 'static,
) -> CmdResult<T> {
    blocking(app, |app| {
        let tracker = app.state::<Tracker>();
        let conn = tracker.stats_reader()?;
        let _revealed = crate::lock::reveal_if_allowed(app, &conn);
        run(&conn)
    })
    .await
}
```

Every question of the dashboard goes through this function:

- `run` is the question itself. It gets a connection and returns an answer or an error.
- `blocking` runs it in a thread of its own. The windows react meanwhile.
- `stats_reader()` is a connection that can only read.
- `reveal_if_allowed` lets this question see [Hidden](../features/privacy-pin.md) names, if the PIN was entered. The guard ends with the function.
- `.await` waits for the answer without holding up a thread.

```admonish tip title="If you know Java"
`query(app, conn -> …)` is the template pattern, as in Spring's `JdbcTemplate`: connection and errors are handled outside, you only write the question. `blocking` is `executor.submit(…)`.
```

## Four connections, one file

| Connection | For | Why apart |
| --- | --- | --- |
| collector's | Writing segments | Must never wait for a slow question |
| `stats_reader` | The dashboard | A year may take a moment |
| `live_reader` | Tray, popup, overlay, live time | Has to answer at once |
| `writer` | Settings and rules | One change after the other |

SQLite allows several readers while somebody writes.

## Which window may do what

The overlay needs almost nothing, so it may do almost nothing:

`app/src-tauri/capabilities/overlay.json`:

```json
  "windows": ["overlay", "overlay-*"],
  "permissions": [
    "core:event:allow-listen",
    "core:event:allow-unlisten",
    "core:window:allow-start-dragging",
    "allow-overlay-move-end",
    "allow-overlay-ready"
  ]
```

It may listen, say that it is ready, and end the move mode. If it called `settings_set`, Tauri would refuse.

A new command therefore has to be in three places: `handler.rs`, `command_names.rs` and the file of the window that calls it. Tests compare them.

```admonish warning title="Watch out"
Never use the database on the main thread. All windows and the tray wait for it. A check rejects commands that aren't `async`.
```

## The lock and quick hiding

`lock.rs` holds whether the dashboard is unlocked, in memory only. `quick.rs` is what makes things more private at once: the popup's request for a rule window, the tray's rule, and private mode.

## Modules

`modules.rs` stores what you chose, works out what is in effect, and starts or stops what has to run: [Module switches](../features/modules.md). A command of a module calls `require` first and answers `module_off` if it is off.

## Read next

- [The user interface](ui.md): the other side of the commands
- [Start and stop](../big-picture/start-and-stop.md)
- [Threads and messages](../big-picture/threads.md)
