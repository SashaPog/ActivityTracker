# tracker-browser: talking to the extension

```admonish abstract title="In short"
- The app's side of the connection to the browser extension.
- It receives messages, remembers what each browser shows, and adds the tab to the heartbeat.
- The engine doesn't know it. It is plugged in as two *stages*.
- Parts of it are also used by the small helper `native-host`.
```

## What is in it

| File | Job |
| --- | --- |
| `protocol.rs` | What a message looks like, in both directions |
| `pipe_server.rs` | Opens the pipe and waits for the helper |
| `hub.rs` | Who is connected, since when, with which version |
| `tabs.rs` | The memory: which tab did each browser show last? Does it fit the window? |
| `stage.rs` | Adds tab and video to the heartbeat |
| `registration.rs` | Tells the browsers where the helper is |

## The way of a message

```mermaid
flowchart TD
  H["native-host"] -- frame --> P["pipe_server"] --> B["hub"] --> T["tabs"]
  T --> S["stage"]
  HB["heartbeat"] --> S --> D["draft with tab"]
```

The upper part runs whenever a message comes. The stage runs once a second and takes what is known then. If ten messages came in that second, only the last state counts.

## A frame

A pipe is a stream of bytes without any borders. So each message starts with its length:

```text
2A 00 00 00  { "t": "tab", "v": 1, … }
└ 42 bytes ┘ └ exactly 42 bytes ────┘
```

Four bytes for the number, the smallest one first. It is the format that browsers prescribe. A message that claims more than 1 MB is refused, so a broken sender can't fill the memory.

## A stage, line by line

The end of the browser's stage says: "a video plays in the window in front".

`crates/tracker-browser/src/stage.rs`:

```rust
        let video = hb.modules.contains(ModuleId::Video)
            && front.is_some_and(|w| self.video_in_front(&tabs, w, front_tab, hb.ts_ms));
        if video {
            draft.signals |= PassiveReason::VIDEO;
        }
```

- `hb.modules.contains(..)`: the user may have switched videos off.
- `front.is_some_and(|w| ..)`: only if there is a window in front, and the video is in it.
- `|=` adds one signal to those that are already there.

It says nothing about active or passive. That is the engine's decision.

```admonish tip title="If you know Java"
A stage is an interceptor: the engine calls a list of them in order, each with the same draft.
```

## Messages never reach the log

If a message can't be read, the error holds its length only. Its content could be an address or a title.

`crates/tracker-browser/src/protocol.rs`:

```rust
    #[error("invalid message ({len} bytes)")]
    Invalid { len: usize },
```

## Who uses it

The shell starts it and plugs in the stages. `native-host` uses the frame format and the pipe. It uses `tracker-base` and `tracker-win`.

```admonish warning title="Watch out"
A new field in a message must be optional. After an update of the app the old extension goes on running until somebody reloads it.
```

## Read next

- [native-host](native-host.md): the other end of the pipe
- [Sites](../features/sites.md): how tab and window are matched
- [API docs of tracker-browser](../../api/tracker_browser/index.html)
