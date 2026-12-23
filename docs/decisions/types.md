# 20. Types are generated, rights are per window

```admonish abstract title="In short"
- TypeScript gets its types from the Rust code.
- Each window may only call the commands it uses.
- **Status:** Built. **Since:** 0.5.1.
```

## Context

User interface and Rust talk in JSON. If a field is renamed on one side, the other only notices when the app runs. And the overlay could call every command, also those that change settings.

## Options

| Option | For | Against |
| --- | --- | --- |
| **Generate, and give out rights one by one** | Differences are found when compiling | A command to run after changes, and lists to maintain |
| Write types by hand | No tool | They drift apart without anybody noticing |

```admonish info title="Options added later"
The records name the choice and its reason, but no full list of alternatives. This comparison was made when the page was written.
```

## Decision

`pnpm types:update` writes the types. A check fails if they are out of date. The overlay may only listen to events, be dragged, and end the move mode.

## Consequences

**Good**

- Rename a field, and the compiler shows every place.
- If something foreign ever ran in the overlay window, it could do almost nothing.

**The price**

- A new command has to be entered in several lists. Tests say which one is missing.
- The table that gives each command its arguments and result is written by hand (task R.16.2). The compiler and a test compare it with the functions.

**Recorded in:** `docs/QUALITY.md`, `docs/AUDIT.md` C1 and Z1, task R.14.4.

## Read next

- [The list that only gets shorter](ratchet.md)
- [Add a statistics query](../guide/how-to/add-statistic.md)
