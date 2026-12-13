# 2. One SQLite file

```admonish abstract title="In short"
- All data is in one file on this PC.
- No server, no cloud, easy to copy.
- **Status:** Built. **Since:** the first version.
```

## Context

A day gives up to a few thousand rows. They must survive a crash, and questions like "top sites this month" must be quick.

## Options

| Option | For | Against |
| --- | --- | --- |
| **SQLite** | One file. Understands SQL. Survives a crash | Only one connection can write at a time |
| A database server | Many can write at once | Has to be installed and run: too much for a small app |
| Text files (JSON, CSV) | Readable by anyone | Each question reads everything. Half a line after a crash |
| Only in memory, saved at the end | Simple | A crash costs the day |

```admonish info title="Options added later"
The records name the choice and its reason, but no full list of alternatives. This comparison was made when the page was written.
```

## Decision

SQLite, in the mode *WAL*. With it, the dashboard can read while the collector writes. Each text (a title, an address) is stored once, and rows point to it by number.

## Consequences

**Good**

- A backup is a copy of one file.
- Questions are SQL, and the database does the adding up.

**The price**

- The file isn't encrypted. Whoever can read your Windows account can read it. Encryption is on the [list for later](../guide/planned/after-mvp.md).
- Writers have to take turns, so there is one for segments and one for settings.

**Recorded in:** `docs/SPEC.md` §1, `docs/spec/store.md`.

## Read next

- [Segments instead of samples](segments.md)
- [Only steps forward, with a backup](migrations.md)
- [What is stored](../guide/big-picture/what-is-stored.md)
