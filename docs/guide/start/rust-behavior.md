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

```admonish tip title="If you know Java"
In Java, `b = a` gives you two references to one object, and the garbage collector frees it some day. In Rust `b = a` **moves** the value: `a` can't be used any more. (Small values like numbers are copied.) There is no garbage collector: a value is freed when its owner goes out of scope.

`&x` is the closest thing to a Java reference, but read-only and only for a while. `&mut x` may change the value, and while it exists nobody else can even look. So a `ConcurrentModificationException` can't happen: such code doesn't compile.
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

```admonish tip title="If you know Java"
`Result` is a checked exception as a return value. `-> Result<Self>` is `throws`, `?` is "let it pass to my caller", `Err(…)` is `throw`. The difference: nothing jumps. You see a `?` at each place that can fail.
```

## A promise: `trait`

`crates/tracker-base/src/stage.rs`:

```rust
pub trait Stage: Send + std::fmt::Debug {
    fn run<'a>(&mut self, hb: &'a Heartbeat, draft: &mut Draft<'a>);
}
```

Anything that has this function `run` is a `Stage`. The browser part is one, the video part another. The engine only knows "a list of stages" and not which ones.

`'a` is a *lifetime*. It tells the compiler that the draft may point into the heartbeat, so the heartbeat has to live at least as long. While reading you can ignore it.

`impl Stage for BrowserStage { … }` is where a type keeps the promise.

```admonish tip title="If you know Java"
A `trait` is an `interface`, and `impl Stage for BrowserStage` is `implements Stage`. It stands apart from the type, so a trait can also be added to a type that already exists. `Box<dyn Stage>` is a variable of the interface type. There is no `extends` for structs.
```

## Boxes: `crate` and `mod`

- A **crate** is a package. It is compiled as one unit and has to list what it uses. This project has [eight of its own](../big-picture/crates.md).
- A **module** (`mod`) is a file or folder inside a crate.
- `use tracker_base::model::State;` means: take `State` from the module `model` of the crate `tracker-base`.

```admonish tip title="If you know Java"
A crate is like a Maven module that becomes a JAR, and its `Cargo.toml` is the `pom.xml`. A `mod` is a package. Without `pub`, things are visible only in their own module and the ones inside it.
```

## Tests

At the end of many files there is a block marked `#[cfg(test)]`. It is only compiled for testing. Tests are good reading: they show how a piece is used, and what should come out.

## Read next

- [The parts](../big-picture/parts.md)
- [Words of the code](../glossary/code.md)
