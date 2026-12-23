# Add a statistics query

```admonish abstract title="In short"
- Example: "How many different apps and sites did I use?"
- Rust asks the database, a command passes it on, a card shows it.
- Start every query with `used()`, so it counts the same time as all others.
- Two lists of tests want to know your query. Then they check it for you.
```

Carried out like this, checked, and undone again: the app doesn't have this card.

## 1. The question

A new file `crates/tracker-stats/src/variety.rs`:

```rust
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Variety {
    pub apps: i64,
    pub sites: i64,
}

/// Counts each app and site with used time in `range` once.
pub fn stats_variety(conn: &Connection, range: TimeRange) -> Result<Variety> {
    let sql = format!(
        "WITH {} SELECT count(DISTINCT CASE WHEN who = 'app' THEN who_id END), \
                count(DISTINCT CASE WHEN who = 'site' THEN who_id END) FROM used",
        used(),
    );
    let mut stmt = conn.prepare_cached(&sql)?;
    let variety = stmt.query_row(params![range.from_ms, range.to_ms], |r| {
        Ok(Variety {
            apps: r.get(0)?,
            sites: r.get(1)?,
        })
    })?;
    Ok(variety)
}
```

- `used()` brings the rule for what counts, and cuts to the range. See [tracker-stats](../modules/stats.md).
- `count(DISTINCT …)` counts each one once, however often you used it.
- `CASE WHEN … END` without `ELSE` gives nothing for the others, and nothing isn't counted.
- `prepare_cached`: SQLite understands the text only once and remembers it.
- `params!` fills in the two question marks: from and to.

In `lib.rs`: `pub mod variety;` and `pub use variety::{Variety, stats_variety};`.

## 2. Test it

In the same file:

```rust
        Seg::new(0, 10, "active").app(1).insert(&conn);
        Seg::new(10, 20, "active").app(2).insert(&conn);
        Seg::new(20, 30, "afk").app(1).insert(&conn);
        Seg::new(30, 40, "away").insert(&conn);
        // …
        assert_eq!(v, Variety { apps: 2, sites: 0 });
```

App 1 twice, app 2 once, away time without an app: that makes 2.

Then put it on the lists:

| List | In `crates/tracker-stats/src/tests/` | Checks |
| --- | --- | --- |
| `queries` | `large_history.rs` | It must not get slower with the years |
| `used_time` | `what_counts.rs` | Hidden time must be missing. Only for queries that return **time**, so not for this one |

## 3. The command

The answer for TypeScript, in `app/src-tauri/src/commands/results.rs`:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Variety"))]
pub struct VarietyDto {
    pub range: TimeRange,
    pub apps: i64,
    pub sites: i64,
}
```

The second line makes the TypeScript type from it. In `commands/stats.rs`:

```rust
#[tauri::command]
pub async fn stats_variety(app: AppHandle, range: RangeArg) -> CmdResult<VarietyDto> {
    super::query(app, move |conn| {
        let hour = tracker_store::settings::DAY_START_HOUR.read(conn)?;
        let r = resolve_range(&range, &TimeZone::system(), hour)?;
        let v = stats::stats_variety(conn, r)?;
        Ok(VarietyDto {
            range: r,
            apps: v.apps,
            sites: v.sites,
        })
    })
    .await
}
```

- `RangeArg` is "the week with this day". `resolve_range` makes two times of it, in the time zone of this PC.
- `query` runs it in the background, with the connection that only reads.

`VarietyDto` is also added to the `use` and `pub use` lines that pass the other results on. Then the name goes into five lists. If you miss one, a test or the compiler complains:

1. `app/src-tauri/src/handler.rs`: `commands::stats::stats_variety,`
2. `app/src-tauri/command_names.rs`: `"stats_variety",`
3. `app/src-tauri/capabilities/default.json`: `"allow-stats-variety",` (with `-`)
4. `app/src-tauri/src/ts_types.rs`: `VarietyDto`
5. `app/src-tauri/src/command_table.rs`: `async stats_variety(range: RangeArg) -> commands::VarietyDto = commands::stats::stats_variety;`. From this line `pnpm types:update` writes the type of the command into `generated.ts`; the compiler compares it with the function, and a test compares the names of the arguments

## 4. TypeScript

`pnpm types:update`, then in `app/src/api/stats.ts`:

```ts
export function statsVariety(range: RangeArg): Promise<Variety> {
  return call("stats_variety", { range });
}
```

## 5. The card

In `app/src/dashboard/cardQueries.ts`, what the card asks and how live time is added:

```ts
/** No live part: the counts are of stored time. */
export const varietyQuery: CardQuery<Variety, Variety> = {
  fetch: (range) => statsVariety(range),
  rangeTo: (v) => v.range.to_ms,
  combine: (v) => v,
};
```

A new file `app/src/dashboard/VarietyCard.tsx`:

```tsx
export function VarietyCard() {
  const { value, error } = useCard(varietyQuery);
  if (value === null) return <CardError error={error} />;
  return (
    <section className="card" aria-label="Variety">
      <div className="label">
        {value.apps} apps and {value.sites} sites
      </div>
    </section>
  );
}
```

And one line in the list `cards` of `app/src/modules/core/manifest.tsx`:

```tsx
    { id: "variety", area: "after", order: 20, Card: VarietyCard },
```

- `useCard` asks again when the day or the range changes, and after each write to the database. A late answer never replaces a newer one.
- The dashboard doesn't have to know the card: it shows what the [manifests](../modules/ui.md) list.

## 6. Finish

1. Describe the command in `docs/spec/stats.md`, where the others are.
2. `pnpm check:all`.
3. Is it fast on a real database? Add it to the queries in `devtools/src/measure.rs` and run `pnpm db:measure`. It measures a copy of the dev database, as it is and grown to a year.

```admonish warning title="Watch out"
This query sees **stored** time only. An app you opened 5 seconds ago is missing until the next write. For a time that ticks, the live part must be added: see [The user interface](../modules/ui.md).
```

## Read next

- [From the database to the screen](../big-picture/to-the-screen.md)
- [Change the database tables](change-tables.md)
