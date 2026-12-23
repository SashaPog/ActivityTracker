# Module switches

```admonish abstract title="In short"
- Parts of the app can be switched off while it runs, under *Settings → Modules*.
- Off means off: no question to Windows, no thread of its own, no new data.
- Old data stays and is still shown.
- A module that needs another one is off without it.
```

## The switches

| Module | Needs | If it is off |
| --- | --- | --- |
| Browser | – | No connection to the extension. A browser is an ordinary app, without sites |
| Video | Browser | A playing video no longer counts as passive |
| Sound | – | Sound doesn't count as passive |
| Microphone | – | A call no longer counts as passive |
| Fullscreen | – | Fullscreen no longer counts as passive |
| Gamepad | – | Controllers aren't asked |
| Background layers | Sound | "Watched" and "Listened" aren't recorded |
| Overlay | – | No panels, no shortcut. Its switch is on the *Overlay* page |

The window in front, input, AFK, away, pause, the database, statistics and the [privacy gate](../../decisions/privacy-gate.md) are the **core**. They have no switch.

## Example: you switch the microphone off

You are in a call and only listen. The last input was at 14:00. At 14:20 you switch *Microphone* off.

| start | end | state | reason |
| --- | --- | --- | --- |
| 14:00 | 14:20 | passive | microphone (4) |
| 14:20 | 14:40 | **afk** | – |

The time before the switch stays as it was. A switch never changes earlier time.

## Example: choice and effect

You switch *Browser* off and later on again. *Video* needs the browser, so it goes off, too, and its switch says why. But the app remembers that you had **chosen** video to be on. So it comes back by itself.

## How it works inside

One table says which modules exist and what each needs:

`crates/tracker-base/src/modules.rs`:

```rust
    switchable(def(Browser, "browser", "Browser", &[], &[])),
    switchable(def(Video, "video", "Video", &[Browser], &[])),
    switchable(def(Sound, "sound", "Sound", &[], &[Browser])),
```

The first list is what a module **needs**, the second what it merely **uses**. A click on a switch then goes this way:

```mermaid
flowchart TD
  C["modules_set<br/>(shell)"] --> S["store the choice"] --> E["work out what is<br/>in effect"]
  E --> H["sampler reads it<br/>at the next second"]
  E --> A["apply: start or stop<br/>the browser connection"]
```

- The stored **choice** and what is **in effect** are two different things. Only the first is saved.
- Each heartbeat carries the set of modules that were on when it was taken. So a sample is never judged by a later click.
- A command that belongs to a module answers `module_off` while it is off.
- The user interface has the same idea: a [manifest](../modules/ui.md) per module, and the cards and pages of a module that is off disappear. A dashboard card stays for days that hold its data.

```admonish question title="Why is this not a setting like all others?"
It is stored like one. But a switch also has to start and stop things while the app runs, and it has needs. That part is in one place, `app/src-tauri/src/modules.rs`.
```

```admonish warning title="Watch out"
Switching off never makes the app less private. Without the browser module, browser titles aren't stored at all.
```

## Read next

- [Decision: modules that can be switched off](../../decisions/modules.md)
- [Settings](settings.md)
