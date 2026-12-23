# 17. The collector in ten parts, proven by recorded days

```admonish abstract title="In short"
- The most important piece of code was taken apart.
- Before that, 1,000 made-up days were recorded, to see that nothing changes.
- **Status:** Built. **Since:** 0.5.1.
```

## Context

The collector decided everything: time, presence, browser, privacy, AFK, writing. Every new feature made it longer, and nobody could change one thing without thinking of all others.

## Options

| Option | For | Against |
| --- | --- | --- |
| **Take it apart, with a recording as proof** | Same behavior, many small parts | A lot of work without anything new to see |
| Write it anew | Clean from the start | Special cases learned the hard way would be lost |
| Leave it | No risk now | Privacy and categories would have come on top |

```admonish info title="Options added later"
The records name the choice and its reason, but no full list of alternatives. This comparison was made when the page was written.
```

## Decision

Ten parts, each with one question, and a collector that only puts them in order. What a module knows (the tab, for example) comes in as a *stage* that is plugged in.

As a proof, the old collector played 1,000 random days from fixed starting numbers, and what it stored and showed was written to a file. The new one had to give the same. That also brought to light an old mistake in the live numbers, which was then repaired in a step of its own.

## Consequences

**Good**

- Each part can be tested alone.
- A new source of knowledge is a new stage, not a change to the collector.

**The price**

- If the behavior is **meant** to change, the recording has to be renewed, in a step of its own.

**Recorded in:** `docs/ARCHITECTURE.md` §3; §4 and §7 of `docs/TARGET-ARCHITECTURE.md` (removed in R.19.3, in git history), `docs/QUALITY.md` "Recorded days", tasks R.10 and R.12.

## Read next

- [Modules that can be switched off](modules.md)
- [The collector's ten parts](../guide/modules/collector.md)
