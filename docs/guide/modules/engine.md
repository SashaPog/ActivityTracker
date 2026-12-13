# tracker-engine: from heartbeats to segments

```admonish abstract title="In short"
- The heart of the app. Heartbeats go in, segments come out.
- Two parts: the **runtime** (threads and messages) and the **collector** (all decisions).
- It knows neither Windows nor browsers nor SQL. It gets those plugged in.
- The collector runs in one thread and takes one message at a time, so it needs no locks.
```

## The two parts

```mermaid
flowchart TD
  subgraph runtime
    S["sampler thread<br/>every second"] -- message --> L["collector thread<br/>one after the other"]
  end
  W["HeartbeatSource"] -. plugged in .-> S
  L --> C["Collector"]
  T["list of stages"] -. plugged in .-> C
  C --> D["SegmentStore<br/>(database)"]
```

`HeartbeatSource`, the stages and `SegmentStore` are traits or lists of them. The shell fills them with the real thing, a test with a fake.

## A tick that doesn't drift

A thread that does its work and then sleeps one second is late by the time of its work, each time. After an hour that adds up. So the sampler works with a fixed grid:

`crates/tracker-engine/src/runtime/sampler.rs`:

```rust
fn next_deadline(origin: u64, period: u64, now: u64) -> u64 {
    let period = period.max(1);
    let elapsed_ticks = now.saturating_sub(origin) / period;
    origin.saturating_add(elapsed_ticks.saturating_add(1).saturating_mul(period))
}
```

- `origin` is when it started, `period` is 1000 ms.
- `elapsed_ticks` is how many whole seconds have passed.
- The next deadline is one tick more, counted **from the start**, not from now.
- `saturating_…` means: if the number gets too large, stay at the largest instead of wrapping around.

**Example.** Start at 5,000. Asking Windows took 30 ms, so it is 5,030. The next deadline is 6,000: it sleeps 970 ms, not 1000.

After two hours of sleep it doesn't send 7,200 heartbeats. The next one is the next point on the grid, and the collector sees that there is a gap.

## The messages

| Message | From | Meaning |
| --- | --- | --- |
| `Heartbeat` | sampler | What was seen this second |
| `Event` | Windows events | Lock, sleep, shutdown |
| `Pause`, `Resume` | tray, popup | Stop and go on |
| `Configure` | settings | The rules have changed |
| `Snapshot` | live view | "Show me what isn't stored yet" |
| `Flush` | shutdown | Write everything now |

```admonish question title="Why one thread with a queue?"
A lock and a heartbeat can come at the same moment. In a queue one of them is simply first. With several threads each decision would have to consider what the others are doing right now.
```

## Who uses it

The shell starts a `Runtime`. The engine itself uses `tracker-base` and `tracker-store`.

That it knows so little pays off in tests: they play [1,000 made-up days](../how-to/wrong-time.md) through the real collector in about 15 seconds.

## Read next

- [The collector's ten parts](collector.md)
- [Threads and messages](../big-picture/threads.md)
- [API docs of tracker-engine](../../api/tracker_engine/index.html)
