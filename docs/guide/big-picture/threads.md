# Threads and messages

```admonish abstract title="In short"
- A thread is a line of work that runs beside others.
- The one that matters is the **collector thread**. It alone decides what happened.
- The others send it messages, which it handles one after the other. So it needs no locks.
```

## Who does what

```mermaid
flowchart LR
  S["Sampler<br/>once a second"] -- "heartbeat" --> Q["Queue"]
  E["System events<br/>lock, sleep, shutdown"] -- "event" --> Q
  U["Tray and dashboard"] -- "pause, new settings,<br/>snapshot please" --> Q
  Q --> C["Collector thread"]
  C --> DB[("Database")]
  X["Browser connections"] -- "latest tabs" --> T["Shared tabs"]
  T -. "read each second" .-> C
```

| Thread | Job |
| --- | --- |
| `tracker-sampler` | Asks Windows once a second and sends a heartbeat |
| `tracker-system-events` | Has an invisible window that Windows tells about lock, sleep and input |
| `tracker-collector` | Handles all messages. The only one that writes segments |
| `browser-pipe`, `browser-conn` | Talk to the browsers |
| `live-ui` | Sends the live numbers to the windows each second |
| main | Windows and tray |

## Why a queue?

Imagine you lock the PC at 14:10:00.4. Two threads have something to say at almost the same time: "the editor is in front" and "locked". If both changed the open segment at once, the result would depend on luck.

With a queue there is only one that acts. It takes the messages in order:

```text
14:10:00.0  heartbeat: editor in front  → the segment gets longer
14:10:00.4  event: lock                 → segment cut at 14:10:00.4, "away" begins
14:10:01.0  heartbeat: lock screen      → "away" gets longer
```

This is what the thread does, all day:

`crates/tracker-engine/src/runtime/collector_loop.rs`:

```rust
    pub(super) fn run(mut self, messages: &mpsc::Receiver<CollectorMsg>) {
        for msg in messages {
            self.handle(msg);
        }
        log_error("final flush failed", self.collector.flush());
    }
```

- `for msg in messages` waits for the next message and takes it out of the queue.
- `handle` does what it says. Only then comes the next one.
- The loop ends when nobody is left who could send. Then what is still in memory is written, once more.

```admonish tip title="If you know Java"
The queue (`mpsc`, a *channel*) is a `BlockingQueue` with one consumer, so the collector thread is a single-thread executor. Two differences: a sent message is **moved**, so the sender can't change it afterwards. And when all senders are gone, the loop ends by itself; no "poison pill" is needed.

For shared state there is `Mutex<T>`, which works like a lock that **contains** the data. You can't reach the data without locking.
```

## Why the browser goes another way

Tabs don't go through the queue. The browser threads write the **latest** state into a small shared place, and the collector looks there at each heartbeat.

```admonish question title="Why"
While tracking is paused, nobody needs tab messages. In a queue they would pile up. A place that only holds the latest state never grows.
```

## The main thread must never wait

All windows and the tray run on the main thread. If it waited for the database, everything would freeze. So each command that uses the database runs on a thread of its own and reports back when it is done.

```admonish info title="Planned"
Parts like the browser connection will get a [switch](../planned/modules.md), and their threads will run only while the part is switched on.
```

## Read next

- [Eight crates and their walls](crates.md)
- [Start and stop](start-and-stop.md)
