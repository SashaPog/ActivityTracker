# tracker-base: the shared words

```admonish abstract title="In short"
- Everything that more than one crate talks about: heartbeat, segment, state, clock.
- Plus the fixed lists and rules that nobody should have twice: browsers, games, addresses.
- It uses no other crate of ours, no database and no Windows call.
- If you don't understand a word in the code, it is probably explained here.
```

## What is in it

| File or folder | Holds |
| --- | --- |
| `model/` | The core types: `Heartbeat`, `Segment`, `State`, `Layer`, `PassiveReason`, ids, `Clock` |
| `draft.rs` | A sample on its way to the privacy gate: names in clear, and signals |
| `source.rs`, `stage.rs` | The promises between the engine and the outside |
| `live.rs` | The time that isn't stored yet |
| `browsers.rs` | The only list of known browsers |
| `web/` | Rules for addresses and titles: what is the site, what is kept |
| `pause.rs` | The pause switch and when it runs out |
| `flavour.rs` | Prod or dev, and what each may do |
| `error.rs`, `logging.rs` | The shared error type, the log file |

## Two clocks

A PC has two ideas of time. The code needs both, so both are in one trait:

`crates/tracker-base/src/model/clock.rs`:

```rust
pub trait Clock: Send + Sync {
    /// Wall clock, UTC epoch ms. May jump (time change, NTP).
    fn now_ms(&self) -> i64;
    /// Monotonic ms since an arbitrary origin. Never goes backwards.
    fn mono_ms(&self) -> u64;
}
```

- `now_ms` is the clock on the wall, in milliseconds since 1970. It is what gets stored. Someone can change it.
- `mono_ms` is a stopwatch that was started at some moment. It only answers "how much later?".
- `Send + Sync` means: several threads may use it.

**Example.** At 10:00:00 the user sets the clock to 12:00:00.

| | before | one second later | difference |
| --- | --- | --- | --- |
| `now_ms` | 10:00:00 | 12:00:01 | 2 h 1 s |
| `mono_ms` | 500,000 | 501,000 | 1 s |

Two differences that don't match: somebody changed the clock. No time has really passed. [Gaps and clock changes](../features/gaps.md) tells what happens then.

Tests use `FakeClock`. `advance(1000)` moves both clocks, `jump_wall(…)` only the one on the wall. So a test of three hours takes a few milliseconds.

```admonish tip title="If you know Java"
`Clock` plays the role of `java.time.Clock` that you inject to test code. `FakeClock` is like `Clock.fixed`, but you can move it forward.
```

## An id is not just a number

Each table has its own type of id: `AppId`, `TitleId`, `SiteId`. All are a wrapped `i64`. If you pass a title's id where an app's is wanted, it doesn't compile.

## Who uses it

Everyone. It uses nobody. That is why it must stay small and calm: a change here compiles everything again.

```admonish warning title="Watch out"
"More than one crate needs it" is the only ticket into this crate. Something that only the collector needs belongs to the collector.
```

## Read next

- [tracker-win](win.md): where the heartbeats come from
- [Words of tracking](../glossary/tracking.md)
- [API docs of tracker-base](../../api/tracker_base/index.html)
