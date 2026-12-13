# The collector's ten parts

```admonish abstract title="In short"
- The collector decides what each second was. It used to be one huge block of code.
- Now it only puts things in order. Each decision is made by a small part with one question.
- The order is fixed: usable? paused? away? who? may it be stored? active? write.
- The parts don't know each other. They hand each other values.
```

## Who answers what

| Part | Its question |
| --- | --- |
| `time_guard` | Is this heartbeat usable, and what happened since the last one? |
| `presence` | Is the person there, and is tracking on? |
| stages | What do the modules know about this second? (browser, video, background) |
| `gate` | May this name be stored? |
| `dictionary` | Which number does this name have? |
| `idle_judge` | Active, passive or AFK? And what does that make of the time before? |
| `main_track` | Does the open segment go on, or does a new one start? |
| `side_tracks` | The same for what plays in the background |
| `journal` | When is it written, and up to when is everything stored? |
| `live` | What does the dashboard show of the time that isn't stored? |

Two small ones help: `merger` joins equal seconds, `pending` remembers the seconds that aren't certain yet.

## One heartbeat on its way

```mermaid
flowchart TD
  H["Heartbeat"] --> T["time_guard"]
  T -- "too late: drop" --> X["nothing"]
  T --> P["presence"]
  P -- paused --> X
  P -- away --> M
  P --> S["stages"] --> G["gate"] --> D["dictionary"] --> J["idle_judge"] --> M["main_track"] --> W["journal"]
```

In the code this is the middle of one function:

`crates/tracker-engine/src/collector/mod.rs`:

```rust
        let mut draft = Draft::new(hb);
        for stage in &mut self.stages {
            stage.run(hb, &mut draft);
        }
        // …
        let front = draft.front.take().map(gate::clear);
        let store = &mut self.journal.store;
        let ids = self
            .dictionary
            .ids(store, Layer::Main, front.as_ref(), hb.ts_ms)?;
```

- `Draft::new(hb)` starts a draft with what Windows saw.
- Each stage may add to it. The browser stage adds the tab, for example.
- `take()` gets the names out. Without a window there are none, and `.map` does nothing.
- `gate::clear` turns names into *cleared* names. The `dictionary` accepts only those. Leave this line out, and it doesn't compile.
- `?` means: on an error, stop here and hand it on.

## Example: the second that changes the past

You read in Word and last touched the mouse at 10:00:00. The limit is 180 s.

1. Until 10:02:59 `idle_judge` says *active* each second, and `pending` remembers the time.
2. At 10:03:00 the limit is reached. The verdict is *AFK*, and it makes a **plan**: 10:00:00–10:03:00 was AFK, too.
3. The collector first writes everything that is open. Only then can stored rows be corrected.
4. `journal` replaces the rows in one transaction.
5. If that fails, the plan stays, and the next write tries again.

```admonish question title="Why is the plan kept until it is stored?"
A full disk or a locked file at that one moment would otherwise leave three minutes as *active* forever. That was a real bug before 0.5.1.
```

## Where a change belongs

| You want to… | Look at |
| --- | --- |
| change when time counts as AFK | `idle_judge`, `state` |
| hide something | `gate` |
| handle a strange clock | `time_guard` |
| write less often | `journal` |
| add a new source of knowledge | a new stage, not here |

```admonish warning title="Watch out"
`mod.rs` should stay boring. If you are writing an `if` about time or apps there, it belongs into one of the parts.
```

## Read next

- [tracker-store](store.md): where the rows go
- [AFK](../features/afk.md): the example in full
- [API docs of the collector](../../api/tracker_engine/collector/index.html)
