# 10. One gate before the database

```admonish abstract title="In short"
- Every name passes one function before it can be stored.
- Whoever forgets it gets a compiler error.
- **Status:** Built. **Since:** 0.5.1.
```

## Context

"Private time is never stored with a name" must hold everywhere: for the window in front, for music in the background, for code written next year. A rule that people have to remember will be forgotten.

## Options

| Option | For | Against |
| --- | --- | --- |
| **A gate that the compiler enforces** | Can't be forgotten | One more type to understand |
| Check at each place that stores | No new idea | One forgotten place is enough |
| Store everything, hide it when showing | Rules can be changed later, also for old time | The secret is on the disk. Each new screen can leak it |

```admonish info title="Options added later"
The records name the choice and its reason, but no full list of alternatives. This comparison was made when the page was written.
```

## Decision

`gate::clear` turns names into `Cleared` names, and is the only function that can. The part that gives names their numbers takes only those. Two tests check that code going around the gate does **not** compile.

## Consequences

**Good**

- [Privacy rules](../guide/features/privacy-rules.md) have one place to go.
- What isn't stored can't leak: not from a backup, not through a new screen.

**The price**

- A rule can't work backwards by itself. Old rows need a cleaning up of their own, which you choose when you add the rule.
- What was never stored can't be brought back if you change your mind.

**Recorded in:** `docs/spec/privacy.md` §6, `docs/ARCHITECTURE.md` §10.

## Read next

- [No network, at all](no-network.md)
- [Privacy by design](../guide/big-picture/privacy.md)
