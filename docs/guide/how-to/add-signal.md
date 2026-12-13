# Add a signal

```admonish abstract title="In short"
- A signal says "somebody may be watching, even without input".
- Example: Windows is in *presentation mode*.
- The way leads through four crates: ask Windows, put it into the heartbeat, name it, test it.
- The database doesn't change: there is room for new signals.
```

As with the other recipes, this one was carried out like this, all checks were green, and then it was undone. It isn't in the app.

```mermaid
flowchart TD
  W["tracker-win<br/>ask Windows"] --> H["Heartbeat<br/>presenting: true"] --> D["Draft<br/>signals |= PRESENTING"] --> J["idle_judge<br/>passive instead of AFK"] --> DB["passive_reason = 16"]
```

## 1. Give it a number

Signals are stored as one number, in which each signal has its own bit: 1, 2, 4, 8. The next free one is 16. In `crates/tracker-base/src/model/state.rs`:

```rust
    /// Windows is in presentation mode.
    pub const PRESENTING: Self = Self(16);
```

**Example.** Sound (1) and presentation (16) together are 17. From 17, both can be read again.

## 2. Make room in the heartbeat

In `crates/tracker-base/src/model/heartbeat.rs`:

```rust
    /// Windows is in presentation mode.
    pub presenting: bool,
```

And in `Draft::new` (`draft.rs`) the field becomes a signal:

```rust
        if hb.presenting {
            signals |= PassiveReason::PRESENTING;
        }
```

## 3. Ask Windows

A new file `crates/tracker-win/src/presenting.rs`:

```rust
/// False if Windows can't say.
pub fn is_presenting() -> bool {
    // SAFETY: the call takes nothing and returns a plain value.
    let state = unsafe { SHQueryUserNotificationState() };
    state.is_ok_and(|s| s == QUNS_PRESENTATION_MODE)
}
```

- The long name is a Windows function. `unsafe`, because Rust can't look into it.
- `is_ok_and(…)`: true if the call worked **and** the answer is this one.

Three more small things:

- `pub mod presenting;` in `lib.rs` of the crate.
- `"Win32_UI_Shell"` in the list of Windows features in its `Cargo.toml`. Only what is listed there gets compiled.
- `presenting: is_presenting(),` in `sample` in `sampler.rs`.

```admonish warning title="Watch out"
`sample` is on the list of functions that may not grow. With one line more the check refuses. Shorten another place in it, or take out a step as a function of its own.
```

## 4. Follow the compiler

Now `cargo test` shows about a dozen errors "missing field `presenting`". Almost all are tests that build a heartbeat by hand. Add `presenting: false`. That is the good side of a strict compiler: you can't forget a place.

## 5. Test what it does

In `crates/tracker-engine/src/collector/tests.rs`, the `Harness` gets a field `presenting` and passes it into its heartbeats. Then:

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

```admonish info title="Planned"
Each signal becomes a source that can be switched off. Then steps 2 and 4 get shorter: [module switches](../planned/modules.md).
```

## Read next

- [Passive](../features/passive.md)
- [tracker-win](../modules/win.md) and [tracker-engine](../modules/engine.md)
