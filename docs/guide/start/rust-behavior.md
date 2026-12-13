# Reading Rust: behavior

```admonish abstract title="In short"
- `&x` lends a value, `&mut x` lends it for changing, plain `x` gives it away.
- `Result` is "worked, or failed with this error". A `?` passes the error on.
- A `trait` is a list of functions that a type promises to have.
- `mod` and `crate` are the boxes that code is sorted into.
```

## Lending and giving: `&`, `&mut`

Every value has one owner. Others can borrow it.

| In a function's head | Means |
| --- | --- |
| `hb: &Heartbeat` | I only look at it |
| `draft: &mut Draft` | I may change it, and nobody else has it meanwhile |
| `names: Names` | I take it; the caller doesn't have it any more |

```admonish question title="Why it matters here"
The compiler checks this, so two threads can't change the same thing at once. In an app with several [threads](../big-picture/threads.md) this rules out a whole kind of bug.
```

## Worked or failed: `Result` and `?`

`crates/tracker-engine/src/collector/config.rs`:

```rust
    pub fn read(conn: &Connection) -> Result<Self> {
        Ok(Self {
            passive_cap_h: PASSIVE_CAP_H.read(conn)?,
            allowlist: QueryAllowlist::with_setting(QUERY_ALLOWLIST.read(conn)?),
        })
    }
```

- `-> Result<Self>`: the answer is a `Config` or an error.
- `?` after a call: if it failed, stop here and hand the error to the caller. If not, go on with the value.
- `Ok(…)` wraps the result of the good case.

Code of this project doesn't use `unwrap()`, which would end the program on an error. A tracker that crashes records nothing.

## A promise: `trait`

`crates/tracker-base/src/stage.rs`:

```rust
pub trait Stage: Send + std::fmt::Debug {
    fn run<'a>(&mut self, hb: &'a Heartbeat, draft: &mut Draft<'a>);
}
```

Anything that has this function `run` is a `Stage`. The browser part is one, the video part another. The engine only knows "a list of stages" and not which ones.

`'a` is a *lifetime*. It tells the compiler that the draft may point into the heartbeat, so the heartbeat has to live at least as long. While reading you can ignore it.

`impl Stage for VideoStage { … }` is where a type keeps the promise.

## Boxes: `crate` and `mod`

- A **crate** is a package. It is compiled as one unit and has to list what it uses. This project has [eight of its own](../big-picture/crates.md).
- A **module** (`mod`) is a file or folder inside a crate.
- `use tracker_base::model::State;` means: take `State` from the module `model` of the crate `tracker-base`.

## Tests

At the end of many files there is a block marked `#[cfg(test)]`. It is only compiled for testing. Tests are good reading: they show how a piece is used, and what should come out.

## Read next

- [The parts](../big-picture/parts.md)
- [Words of the code](../glossary/code.md)
