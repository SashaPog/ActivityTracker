# 18. One description per setting

```admonish abstract title="In short"
- Name, type, default, limits: each setting is described once.
- Reading, checking and writing follow from that.
- **Status:** Built. **Since:** 0.5.1.
```

## Context

What a setting is was spread over several places: reading, checking, writing. Each new one had to be added to all of them.

## Options

| Option | For | Against |
| --- | --- | --- |
| **One table in the code** | A new setting is one entry | The table's code is a bit abstract |
| One large object with all settings | Easy to read | Each module would have to know all settings. One broken value could take the others with it |
| A file for the user to edit | No settings page needed | Mistakes while typing. Two places for data |

```admonish info title="Options added later"
The records name the choice and its reason, but no full list of alternatives. This comparison was made when the page was written.
```

## Decision

Each setting is a `Setting<T>` with key, default and limits. In the database there is a row only for what was changed.

## Consequences

**Good**

- One test goes through all settings and checks defaults and limits.
- A better default later reaches all who never touched the setting.

**The price**

- The name on the screen and the help text are not in the table. The settings page will be written by hand and take limits and defaults from the table ([Polish](../guide/planned/polish.md), December 19).

**Recorded in:** `docs/spec/store.md`, `docs/AUDIT.md` A5, task R.13.

## Read next

- [One definition of counted time](counted-time.md)
- [Add a setting](../guide/how-to/add-setting.md)
