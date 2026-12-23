# Add a signal

```admonish abstract title="In short"
- A signal says "somebody may be watching, even without input".
- Example: Windows is in *presentation mode*.
- The way is short: name it, ask Windows, test it, say where it counts.
- The database doesn't change: there is room for new signals.
```

As with the other recipes, this one was carried out like this, all checks were green, and then it was undone. It isn't in the app.

```mermaid
flowchart TD
  W["tracker-win<br/>ask Windows"] --> H["Heartbeat<br/>signals |= PRESENTING"] --> D["Draft"] --> J["idle_judge<br/>passive instead of AFK"] --> DB["passive_reason = 16"]
```

## 1. Give it a number

Signals are stored as one number, in which each signal has its own bit: 1, 2, 4, 8. The next free one is 16. In `crates/tracker-base/src/model/state.rs`:

```rust
    /// Windows is in presentation mode.
    pub const PRESENTING: Self = Self(16);
```

**Example.** Sound (1) and presentation (16) together are 17. From 17, both can be read again.

## 2. Ask Windows

A new file `crates/tracker-win/src/presenting.rs`:

```rust
//! Presentation mode.

use windows::Win32::UI::Shell::{QUNS_PRESENTATION_MODE, SHQueryUserNotificationState};

/// False if Windows can't say.
pub fn is_presenting() -> bool {
    // SAFETY: the call takes nothing and returns a plain value.
    let state = unsafe { SHQueryUserNotificationState() };
    state.is_ok_and(|s| s == QUNS_PRESENTATION_MODE)
}
```

- The long name is a Windows function. `unsafe`, because Rust can't look into it.
- `is_ok_and(…)`: true if the call worked **and** the answer is this one.

Two small things make it compile:

- `pub mod presenting;` in `lib.rs` of the crate.
- `"Win32_UI_Shell"` in the list of Windows features in its `Cargo.toml`. Only what is listed there gets compiled.

## 3. Put it with the other sources

All passive sources are asked in one place, `PassiveSources::read` in `crates/tracker-win/src/passive.rs`. There, before the gamepads:

```rust
        if is_presenting() {
            seen.signals |= PassiveReason::PRESENTING;
        }
```

and at the top of the file `use super::presenting::is_presenting;`.

The heartbeat needs no new field: all signals travel as bits in `signals`. So the draft, the database and the tests take it as it is.

```admonish question title="Should it have a switch?"
The other sources are [modules](../features/modules.md) that can be switched off, and their source asks `modules.contains(…)` first. A new module is a row in `crates/tracker-base/src/modules.rs` and a stored setting. This example leaves it out.
```

## 4. Teach the test harness

The tests of the collector build their heartbeats in one place, the `Harness` in `crates/tracker-engine/src/collector/tests.rs`. It gets a field `presenting: bool` (false at the start), and `signals()` there adds the bit:

```rust
        let mut seen = signals(
            self.audio && on(ModuleId::Sound),
            self.fullscreen && on(ModuleId::Fullscreen),
            self.mic && on(ModuleId::Microphone),
        );
        if self.presenting {
            seen |= PassiveReason::PRESENTING;
        }
        seen
```

## 5. Test what it does

Then, in the same file:

```rust
#[test]
fn presenting_is_passive() {
    let mut h = Harness::new();
    let w = window("powerpnt.exe", "Plan");
    h.presenting = true;
    h.ticks(10, Some(&w), true);
    h.ticks(200, Some(&w), false);
    assert_eq!(
        h.states(),
        [st(0, 9, "active", 0), st(9, 210, "passive", 16)]
    );
}
```

- 10 seconds with input, then 200 without. The limit is 180 s.
- The last input was in second 9. So from 9 on it is *passive*, with reason 16.
- Without the signal it would say `"afk"`. Try it: a test that can't fail proves nothing.

## 6. Decide where it counts

By default, a new signal counts for normal apps and browsers. For games only microphone and video count, so it does nothing there. That list is in `PassivePolicy`. See [When signals don't count](../features/passive-limits.md).

## 7. Finish

1. `docs/SPEC.md` §4.2 and the table in `docs/spec/store.md`: the signal and its number.
2. `cargo test -p tracker-engine --lib recorded_days`: the 1,000 days must be unchanged, since nobody presents in them. Then give them a step that does (`docs/QUALITY.md`, "Recorded days").
3. `pnpm check:all`, then try it in the dev app.

## Read next

- [Passive](../features/passive.md)
- [tracker-win](../modules/win.md) and [tracker-engine](../modules/engine.md)
