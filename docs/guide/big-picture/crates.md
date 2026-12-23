# Eight crates and their walls

```admonish abstract title="In short"
- A crate is a package of Rust code with a list of what it may use.
- The logic is split into eight. If one uses another that isn't on its list, it doesn't compile.
- The engine in the middle doesn't know the browser, Windows or the overlay. The program around it plugs them in.
```

## The map

```mermaid
flowchart TD
  shell["app/src-tauri<br/>plugs everything together"] --> engine & browser & overlay & win
  host["native-host"] --> browser
  overlay --> stats --> store --> base
  engine --> store
  browser --> win --> signals --> base
```

An arrow means "uses". Everything may use `tracker-base`, and arrows never form a circle. (A few direct arrows are left out: the shell also uses the rest, and the overlay also uses the store.)

| Crate | Job in one sentence |
| --- | --- |
| `tracker-base` | The words all others share: heartbeat, segment, state, clock |
| `tracker-win` | Asks Windows. The only place for Windows calls |
| `tracker-signals` | Thinks about what Windows said: is this sound real, does this window cover that one? |
| `tracker-engine` | Turns heartbeats into segments: the collector and its threads |
| `tracker-store` | Reads and writes the database |
| `tracker-stats` | Adds up stored and live time |
| `tracker-browser` | Talks to the extension and finds out which tab a window shows |
| `tracker-overlay` | What the overlay shows, and where |

## What the walls are good for

**Example: how does the collector get its heartbeats?** It only knows this promise:

`crates/tracker-base/src/source.rs`:

```rust
pub trait HeartbeatSource {
    /// Samples all signals at wall time `ts_ms` / monotonic time `mono_ms`.
    fn sample(&mut self, ts_ms: i64, mono_ms: u64) -> Heartbeat;
}
```

In the app, the part that asks Windows keeps this promise. In a test it is a fake that returns made-up heartbeats. So a whole day can be played through in milliseconds, without a real window or mouse.

The plugging together happens in one file, and it is short:

`app/src-tauri/src/sources.rs`:

```rust
    vec![
        Box::new(BrowserStage::new(tabs.clone())),
        Box::new(VideoStage::new(tabs.clone())),
        Box::<Background>::default(),
    ]
```

This is the list of *stages*, in the order in which they add to a heartbeat. The engine gets the list and runs it, without knowing what is on it.

```admonish tip title="If you know Java"
Think of a Maven build with eight modules, where the engine module holds the interfaces and the app module wires in the implementations. It is dependency injection by hand: no Spring, just a list passed to a constructor.
```

```admonish question title="Why not one big crate?"
That is how it was before. Over time every part had learned to use every other part, and a change in one place broke another. A rule on paper didn't stop that, the compiler does.
```

Besides the crates there are [modules](../features/modules.md): browser, sound, overlay and others can be switched off while the app runs. A module is not the same as a crate: sound, microphone and gamepad share `tracker-win` and `tracker-signals`.

## Read next

- [Start and stop](start-and-stop.md)
- [Rust API docs](../../api/tracker_base/index.html): every type of every crate
