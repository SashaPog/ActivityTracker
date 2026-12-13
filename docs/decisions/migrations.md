# 15. Only steps forward, with a backup

```admonish abstract title="In short"
- Tables change in numbered steps that run once.
- There is no way back except the backup, and that is made automatically.
- **Status:** Built. **Since:** 0.3.0.
```

## Context

Others run older versions. Somebody may go from the first one straight to the newest, without reading any instructions.

## Options

| Option | For | Against |
| --- | --- | --- |
| **Steps forward, plus a copy before** | One way, and it can be tested from each old version | Going back loses what was tracked since |
| Steps back as well | You could return | Each step twice. And a deleted column can't come back anyway |
| Delete and begin anew | No work | Not acceptable: it is somebody's history |

```admonish info title="Options added later"
The records name the choice and its reason, but no full list of alternatives. This comparison was made when the page was written.
```

## Decision

Numbered SQL files, each in a transaction of its own. Before a new version touches the file, it is copied, and the newest five copies are kept. If the copy fails, the app doesn't start. A file from a newer version is refused with an explanation.

## Consequences

**Good**

- Each release is tried with databases of all older ones.

**The price**

- A released step can never be corrected, only followed by another.

**Recorded in:** `docs/spec/store.md` §5.4, `docs/SPEC.md` §10.1.

## Read next

- [Eight crates, enforced by the compiler](crates.md)
- [Change the database tables](../guide/how-to/change-tables.md)
