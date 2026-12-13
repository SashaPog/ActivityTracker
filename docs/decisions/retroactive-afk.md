# 5. AFK changes the past

```admonish abstract title="In short"
- If you don't touch anything for 3 minutes, those 3 minutes become AFK, too.
- Until it is certain, the time is *pending*.
- **Status:** Built. **Since:** 0.3.0.
```

## Context

After 180 seconds without input the app knows that you left. But you left at the beginning of those 180 seconds, not at the end.

## Options

| Option | For | Against |
| --- | --- | --- |
| **Correct the time back to the last input** | The numbers are true | Rows that are already stored must be changed |
| AFK only from then on | Nothing ever changes | Each break counts 3 minutes as work. With ten breaks that is half an hour |
| Wait with storing until it is certain | Nothing has to be corrected | A crash loses everything that was waiting |

```admonish info title="Options added later"
The records name the choice and its reason, but no full list of alternatives. This comparison was made when the page was written.
```

## Decision

Time without input is first stored as *active* and remembered as pending. When the limit is reached, the rows since the last input are replaced, all at once. If writing fails, it is tried again.

| | At 10:02:59 | At 10:03:00 |
| --- | --- | --- |
| since 10:00:00 | active | **afk** |

## Consequences

**Good**

- The dashboard shows what you did.
- The limit can differ for each app: a game 60 s, a browser 300 s.

**The price**

- The dashboard needs a place for "not certain yet". It shows that time in grey.
- It is one of the most difficult parts of the collector, and it has many tests.

**Recorded in:** `docs/SPEC.md` §4.3.

## Read next

- [Only real input counts](raw-input.md)
- [AFK](../guide/features/afk.md)
