# Module switches

```admonish info title="Planned"
Nothing on this page is built yet. It repeats what the spec and the task list say on December 13, 2026, and may change.
```

```admonish abstract title="In short"
- Parts of the app can be switched off while it runs: browser, sound, overlay and others.
- Off means off: no thread, no question to Windows, no new data.
- Old data stays and is shown.
- A module that needs another one is off without it.
```

## How it is meant to work

*Settings* gets a page *Modules* with one switch each:

```text
Browser            [on ]
  Video            [on ]
Sound              [off]
  Background       [off]  needs Sound
Microphone         [on ]
Fullscreen         [on ]
Gamepad            [on ]
Overlay            [off]
```

| Module | Needs | If it is off |
| --- | --- | --- |
| Browser | – | No connection to the extension. Browser time without sites |
| Video | Browser | A playing video no longer counts as passive |
| Sound | – | Sound doesn't count, neither of apps nor of tabs |
| Microphone | – | A call no longer counts as passive |
| Fullscreen | – | Fullscreen no longer counts as passive |
| Gamepad | – | Controllers aren't asked |
| Background | Sound | "Watching" and "Listening" aren't recorded |
| Overlay | – | No panels, no shortcut |

Categories and reports get a switch when they exist. Privacy gets none: it is part of the core (session 6.0).

## Example: you switch the microphone off

You are in a call and only listen. The last input was at 14:00. At 14:20 you switch *Microphone* off.

| start | end | state | reason |
| --- | --- | --- | --- |
| 14:00 | 14:20 | passive | microphone (4) |
| 14:20 | 14:40 | **afk** | – |

The time before the switch stays as it was. A switch never changes earlier time.

## Example: choice and effect

You switch *Browser* off and later on again. *Video* needs the browser, so it goes off, too. But the app remembers that you had **chosen** video to be on. So it comes back by itself.

## What is decided

- **Always on** is the core: the window in front, input, AFK, away, pause, database, backups, settings, statistics, tray, dashboard and the [privacy gate](../../decisions/privacy-gate.md).
- **Switching off never makes the app less private.** Without the browser module, browser titles aren't stored at all.
- **Sound and Microphone are two switches** (owner).
- An update leaves everything on that was on.
- The extension shows "switched off". An old version of it shows "not running".
- A card without a module disappears, but it is still there for days that have data.

## What is open

Nothing is named in the documents.

**Tasks:** R.15.1 (measure first), R.15.2 (table and page), R.15.3 (sound, microphone, fullscreen, gamepad), R.15.4 (a connection that can be stopped), R.15.5 (browser, video), R.15.6 (background, overlay). R.15.7 (privacy) was dropped in 6.0.

## Read next

- [UI modules and the grid](dashboard-grid.md): the same idea for the dashboard
- [Decision: modules that can be switched off](../../decisions/modules.md)
