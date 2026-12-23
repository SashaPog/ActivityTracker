# One second, step by step

```admonish abstract title="In short"
- Once a second, one heartbeat travels through the collector.
- The steps have a fixed order: check the time, add what the browser knows, **privacy gate**, judge the state, merge, store.
- Most seconds change nothing. They only make the open segment one second longer.
```

## The way of a heartbeat

```mermaid
flowchart TD
  HB["Heartbeat<br/>what Windows says"] --> T["Time guard<br/>usable?"]
  T --> P["Presence<br/>paused or away?"]
  P --> S["Stages<br/>browser, video, background<br/>add what they know"]
  S --> G["Privacy gate<br/>what may be stored?"]
  G --> D["Dictionary<br/>names become ids"]
  D --> J["Idle judge<br/>active, passive, AFK?"]
  J --> M["Tracks<br/>longer segment or a new one?"]
  M --> W["Journal<br/>every 10 s to the database"]
```

## An example: 14:00:07

You are typing in the editor. At 14:00:07 the sampler builds this heartbeat (shortened):

```text
ts_ms          14:00:07.000
window         code.exe, "main.rs"
last_input_ms  14:00:06.800
signals        none
```

| Step | Asks | Answer here |
| --- | --- | --- |
| Time guard | Did a second pass since the last heartbeat? | Yes, go on |
| Presence | Paused? Locked? | No |
| Stages of the modules that are on | Is it a browser? Does a video play? | No, nothing to add |
| Gate | Does anything have to be hidden? | No |
| Dictionary | Which ids do `code.exe` and "main.rs" have? | App 2, title 2, remembered from the last second |
| Idle judge | How long since the last input? | 0.2 s, less than 3 minutes: **active** |
| Tracks | Same as the open segment? | Yes: its end moves to 14:00:08 |
| Journal | 10 s since the last write? | Not yet |

So this second changed one number in memory, and the database wasn't touched.

## When something changes

Now you switch to Chrome at 14:00:20. In the step *Tracks* the app is a different one, so the editor's segment is closed and a new one opens. Both are written with the next batch.

This is the rule, from the file that merges:

`crates/tracker-engine/src/collector/merger.rs`:

```rust
        if let Some(open) = &mut self.open
            && open.key == key
            && ts_ms - open.end_ms <= MERGE_GAP_MS
        {
            open.end_ms = open.end_ms.max(sample_end);
            return Ok(Merge::Extended);
        }
```

- *If there is an open segment,*
- *and it has the same key* (layer, state, app, title, page, …),
- *and the hole between them is at most 3 seconds:*
- move its end, and report "extended".

In any other case the code below it closes the segment and starts a new one.

```admonish question title="Why this order?"
The gate comes before the dictionary, because the dictionary writes names into the database. What must not be stored has to be gone by then. The compiler enforces this order: see [Privacy by design](privacy.md).
```

<details>
<summary>What the first two steps catch</summary>

- **Late heartbeats.** You lock the PC, and a heartbeat from just before arrives afterwards. It is dropped.
- **Holes.** No heartbeats for more than 60 seconds and nobody said why: that time is stored as away, reason unknown.
- **Clock changes.** If the PC's clock moves by more than 5 seconds against a second clock that can't be set, a fresh segment starts. Otherwise a segment could end before it began.

</details>

## Read next

- [Example: you leave the desk](leaving-the-desk.md)
- [Threads and messages](threads.md): who runs these steps
