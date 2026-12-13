# Reading Rust: values

```admonish abstract title="In short"
- Enough Rust to **read** the code of this project, not to write it.
- `struct` is a record, `enum` is a choice, `Option` is "maybe nothing".
- `match` handles every case, and the compiler checks that none is missing.
- All times are whole numbers: milliseconds.
```

## A record: `struct`

`crates/tracker-base/src/model/segment.rs`:

```rust
pub struct Segment {
    /// `None` until the writer inserts it.
    pub id: Option<SegmentId>,
    pub start_ms: i64,
    pub end_ms: i64,
    pub key: SampleKey,
    // …
}
```

- `pub` means that code outside this file may use it.
- `start_ms: i64` is a field with its type. `i64` is a whole number with a sign.
- `///` starts a comment that also goes into the [API docs](../../api/tracker_base/model/index.html).

```admonish tip title="If you know Java"
A `struct` is like a `record`: named fields, no class hierarchy. Its methods stand outside, in an `impl Segment { … }` block. `i64` is `long`, `u32` is an `int` that can't be negative.
```

## Maybe nothing: `Option`

`Option<SegmentId>` is either `Some(id)` or `None`. There is no `null` in Rust. If a value can be missing, its type says so, and the code has to handle it.

```admonish tip title="If you know Java"
`Option<T>` is `Optional<T>`, but used everywhere, also for fields. And since there is no `null`, a plain `SegmentId` is always there: no `NullPointerException`.
```

## A choice: `enum`

`crates/tracker-base/src/model/state.rs`:

```rust
pub enum State {
    Active,
    Passive,
    Afk,
    Away,
}
```

A `State` is exactly one of these four. A typo like `"actve"` can't happen.

The choices may carry values. This is a pause:

`crates/tracker-base/src/pause.rs`:

```rust
pub enum Pause {
    /// Until this wall time, UTC epoch ms; then tracking resumes by itself.
    Until(i64),
    /// Until resumed by hand.
    UntilResumed,
}
```

```admonish tip title="If you know Java"
`State` is like a Java enum. `Pause` is more: a `sealed interface` with one record per case, `record Until(long ms)` and `record UntilResumed()`. In Rust both are just `enum`.
```

## Handling each case: `match`

`crates/tracker-base/src/pause.rs`:

```rust
    pub fn is_over(self, now_ms: i64) -> bool {
        match self {
            Pause::Until(until) => now_ms >= until,
            Pause::UntilResumed => false,
        }
    }
```

Line by line:

1. A function `is_over` that takes the pause (`self`) and the current time, and answers yes or no (`bool`).
2. `match self`: which of the two is it?
3. A timed pause is over once the time has come. `until` is the number inside.
4. The other kind is never over by itself.

There is no `return`: the last expression of a function is its result.

```admonish tip title="If you know Java"
`match` is a `switch` expression with patterns. `Pause::Until(until) =>` is `case Until(long until) ->`. Leaving out a case is a compile error, as with a sealed interface.
```

## Numbers that can't be mixed up

`crates/tracker-base/src/model/ids.rs`:

```rust
id_type!(
    /// Row id in `apps`.
    AppId
);
```

`AppId` and `TitleId` are both just numbers, but different types. Passing a title's id where an app's is expected doesn't compile. (`id_type!` is a *macro*: it writes the same few lines for each id.)

## Time

Times are UTC milliseconds since 1970, and names end in `_ms`. So `180_000` is three minutes; the `_` only helps the eye.

## Read next

- [Reading Rust: behavior](rust-behavior.md)
