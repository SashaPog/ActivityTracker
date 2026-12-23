# tracker-win: questions to Windows

```admonish abstract title="In short"
- The only crate that calls Windows functions.
- Once a second it fills a heartbeat: window, input, sound, microphone, gamepad.
- It also reports events: lock, sleep, sign-out.
- It decides as little as possible. What an answer means is worked out in `tracker-signals`.
```

## What is in it

| File | Asks Windows |
| --- | --- |
| `window.rs` | Which window is in front? Its title, size and program |
| `process.rs`, `process_cache.rs` | Which file belongs to this process? Remembered, because asking is slow |
| `raw_input.rs`, `idle.rs` | When was the last key press or mouse move? |
| `gamepad.rs` | What do the controllers say? |
| `audio.rs` | Which programs are making sound? Is the microphone in use? |
| `fullscreen.rs` | Does the window cover the whole monitor? |
| `background.rs` | Which other windows play something, and where are they? |
| `events.rs` | Tell me about lock, sleep and shutdown |
| `passive.rs` | The sources of passive signals, each with its module |
| `sampler.rs` | Puts all answers into one heartbeat |
| `pipe.rs`, `registry.rs` | The connection to the browser's helper |
| `dialog.rs`, `instance.rs` | An error box; whether the app is already running |

## A call, line by line

Windows functions are written in C. Rust can't check what they do, so each call is marked:

`crates/tracker-win/src/gamepad.rs`:

```rust
        let mut state = XINPUT_STATE::default();
        // SAFETY: `state` is a valid out-pointer for the duration of the
        // call; a slot without a controller returns an error code.
        let res = unsafe { XInputGetState(u32::try_from(slot).ok()?, &mut state) };
```

- `XINPUT_STATE::default()` is an empty form, as Windows wants it.
- `unsafe { … }` says: "the compiler can't prove this is fine, I checked it".
- The `SAFETY` comment says *why* it is fine. A lint complains if it is missing.
- `&mut state` lets Windows fill in the form.

In this crate, `unsafe` is allowed. In every other crate of the tracker one line forbids it:

`crates/tracker-engine/src/lib.rs`:

```rust
#![forbid(unsafe_code)]
```

So if the app ever crashes hard, there is one folder to search.

```admonish tip title="If you know Java"
This is the JNI corner of the project. `unsafe` is the part where the garbage collector and the bounds checks no longer protect you.
```

## Where the line to tracker-signals is

**Example: the gamepad.** `tracker-win` reads a controller and returns plain numbers: buttons, sticks, a packet number. Whether a stick that moved from 120 to 180 is a thumb or just wear is decided in [tracker-signals](signals.md). That rule can be tested on any PC, without a controller.

```admonish question title="Why not test this crate the same way?"
A few tests here do ask the real Windows, for example that reading empty controller slots does no harm. But a test can't press a key or lock the screen. So the less is decided here, the less remains untested.
```

## Who uses it

The shell (`app/src-tauri`) starts it. `tracker-browser` uses its pipes and the registry. The engine doesn't know it: it only knows the promise `HeartbeatSource`.

A heartbeat carries its signals as bits and the set of [modules](../features/modules.md) that are on. A source whose module is off makes no Windows call.

## Read next

- [tracker-signals](signals.md): what the answers mean
- [Real input](../features/input.md): why there are two ways to ask for the last input
- [API docs of tracker-win](../../api/tracker_win/index.html)
