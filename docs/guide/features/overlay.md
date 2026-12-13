# The overlay

```admonish abstract title="In short"
- Small panels that float over other windows, also over games.
- They show what is in front, the session time and today's total.
- They can't be clicked and never take the focus.
- Off by default. When hidden, they don't exist at all.
```

## What it shows

| Widget | Content |
| --- | --- |
| Pill | One line: app, session, AFK |
| Card | Session in large, state, today's total |
| Blocks | Browser, Games and Apps today |

You choose which are on, in *Settings → Overlay*: together in one panel or each on its own, in a corner or dragged anywhere.

## An ordinary window

Many game overlays put their own code **into** the game. Anti-cheat systems may take that for a cheat. This one is a normal window with special properties:

`app/src-tauri/src/overlay.rs`:

```rust
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        // Shown without activation and never activated (WS_EX_NOACTIVATE).
        .focused(false)
        .focusable(false)
```

No frame, always on top, not in the taskbar, and never in focus. One more line makes clicks go through to the window below:

`app/src-tauri/src/overlay.rs`:

```rust
    w.set_ignore_cursor_events(true)?;
```

```admonish warning title="Watch out"
In *exclusive* fullscreen a game has the screen to itself, and no window can lie above it. Use "borderless" in the game's settings.
```

## Step by step, once a second

1. Should it be visible? Switched on, not hidden, and with *Only show over games* a game has to be in front.
2. No: the windows are closed.
3. Yes: calculate size and place, and open what is missing.
4. Send each panel its numbers.

The shortcut <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>O</kbd> shows and hides it. You can change it.

```admonish question title="Why close instead of hide?"
Each window holds a small browser engine. One panel costs about 78 MB of memory. A hidden window would go on costing that; a closed one costs nothing.
```

## Example: what is a session?

A session is how long you have been with an app. You play, look something up, and play on:

| | In front |
| --- | --- |
| 20:00 – 20:30 | Game |
| 20:30 – 20:33 | Browser |
| 20:33 – 20:40 | Game |

At 20:40 the overlay shows, depending on the setting:

| Rule | Session | Why |
| --- | --- | --- |
| Keep for 5 min (default) | **37 min** | The break was short, so the session goes on. The 3 browser minutes aren't counted |
| Restart on switch | **7 min** | Each change starts anew |

AFK doesn't end a session, away always does.

<details>
<summary>Moving panels</summary>

Clicks go through the panels, so you can't simply drag them. *Move* in the settings makes them normal windows for a moment, with a frame and the buttons *Done* and *Cancel*.

The place is stored per monitor. If that monitor is gone, the panel goes to the main one, and it is always pushed back inside the visible area.

</details>

```admonish info title="Planned"
Widgets will be entries in a table, so that a new one needs fewer changes. The first one is for [categories](../planned/overlay-widgets.md).
```

## Read next

- [Tray and start with Windows](tray.md)
- [From the database to the screen](../big-picture/to-the-screen.md): where the numbers come from
