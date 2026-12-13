# 19. One definition of counted time

```admonish abstract title="In short"
- What counts as used time is written in one place.
- All statistics, tray, overlay and popup build on it.
- **Status:** Built. **Since:** 0.5.1.
```

## Context

The same condition stood in several queries, in different forms. For privacy, each would have needed the same new rule. Besides, two kinds of time have to be added: what is stored, and what isn't yet.

## Options

| Option | For | Against |
| --- | --- | --- |
| **A shared piece of SQL** | One place, and each query stays free in what it does with it | SQL put together from text |
| A view in the database | Pure SQL | Can't be given the range, which makes it hard to read only a part |
| Load rows, add up in Rust | Everything in one language | A year of rows for one number |

```admonish info title="Options added later"
The records name the choice and its reason, but no full list of alternatives. This comparison was made when the page was written.
```

## Decision

`used()` gives a table of time that counts, cut to the range. Stored and live time meet at one fixed point, *settled*: before it the database counts, after it the live part. So no second counts twice.

It reads only rows near the range. Without the matching index, refreshing "today" took 182 ms with a year of data; with it 1.6 ms.

## Consequences

**Good**

- A test puts a row that must not count into the database and checks that it is missing **everywhere**.
- Speed doesn't depend on how long the app has been in use.

**The price**

- The dashboard adds stored and live time in TypeScript, the tray in Rust. A test has to keep both equal.

**Recorded in:** `docs/spec/stats.md`, `docs/PERF.md`, tasks R.0.6 and R.14.2.

## Read next

- [Types are generated, rights are per window](types.md)
- [tracker-stats](../guide/modules/stats.md)
