# Real input: mouse, keyboard, gamepad

```admonish abstract title="In short"
- The app needs to know *when* you last did something, never *what*.
- Some programs fake mouse movements. Windows' simple answer counts those too.
- So the app asks Windows which device an input came from. No device means fake.
- Gamepads are asked separately, once a second.
```

## The problem

Windows has a simple function for "when was the last input?". But programs can create input, too. One game moves the mouse by itself about every 50 seconds. With a limit of 60 seconds you would never be AFK in it.

| Time | Who | Simple answer | Right answer |
| --- | --- | --- | --- |
| 20:30:00 | you | 20:30:00 | 20:30:00 |
| 20:30:50 | the game | 20:30:50 | 20:30:00 |
| 20:31:00 | – | idle 10 s → active | idle 60 s → **AFK** |

## Step by step

1. The app has an invisible window and asks Windows to tell it about each mouse and keyboard input. This is called *Raw Input*.
2. For each message the app reads only the **header**. It names the device. The key itself is in another part, which is never read.
3. A device is there: the time is noted. No device: a program made it, so it is ignored.
4. Each second the sampler takes the noted time into the heartbeat.

`crates/tracker-win/src/raw_input.rs`:

```rust
    let kind = header.dwType;
    if kind != RIM_TYPEMOUSE.0 && kind != RIM_TYPEKEYBOARD.0 {
        return None;
    }
    Some(!header.hDevice.is_invalid())
```

- Neither mouse nor keyboard: `None`, "not my business".
- `hDevice` is the device. If it is valid, the answer is `Some(true)`: real input.

```admonish question title="Why not simply listen to all keys?"
It isn't needed, and nobody should have to trust that a tracker doesn't look. A program that never asks for the keys can't leak them.
```

## When Raw Input doesn't work

Then the app falls back to the simple answer, fake input included:

- The registration failed or was lost. It is checked again and again and renewed.
- The window in front runs **as administrator** and the tracker doesn't. Windows may then keep its input from the tracker.

## Gamepads

Windows doesn't report them as input at all. So the app reads up to four of them each second and compares with the second before.

A worn stick is never quite still. So not every change counts:

`crates/tracker-signals/src/gamepad.rs`:

```rust
    now.packet != prev.packet && (now.buttons != prev.buttons || beyond(now) || beyond(prev))
```

- Something must have changed at all (`packet` is a counter),
- **and** either a button changed, or a stick or trigger is, or was, out of its rest zone.

Asking an empty slot is slow, so that happens only every 5 seconds.

## Switching the gamepad off

*Gamepad* is a [module](modules.md). Off, the controllers aren't asked at all, and what was known about them is forgotten.

## Read next

- [AFK](afk.md): what the time of the last input is used for
- [Away](away.md)
