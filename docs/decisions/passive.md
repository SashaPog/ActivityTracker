# 7. Watching counts, but not everywhere

```admonish abstract title="In short"
- Sound, fullscreen, a call or a video mean: somebody may be there without input.
- Games are an exception, and after 3 hours it ends.
- **Status:** Built. **Since:** 0.5.0.
```

## Context

Whoever watches a film doesn't touch the mouse. By the AFK rule alone, each film would be a break. But a game always makes sound and fills the screen, also when nobody plays.

## Options

| Option | For | Against |
| --- | --- | --- |
| **A state of its own, with rules per kind of app** | Films count, idle games don't | More rules to explain |
| Count watching as active | Simple | You could no longer see how much you only watched |
| Any sound prevents AFK | One rule | An idle game would run all night as used |

```admonish info title="Options added later"
The records name the choice and its reason, but no full list of alternatives. This comparison was made when the page was written.
```

## Decision

A third state, *passive*. All signals count for apps and browsers; for games only the microphone and a playing video. The last input may be at most 3 hours ago; after that it is AFK. The limit can be changed from 1 to 24 hours.

## Consequences

**Good**

- "Played 2 h" means played.
- You can see how much of the time you only watched.

**The price**

- A film longer than 3 hours without any touch turns AFK near the end.
- Only browsers can say whether a video really plays. Other apps are judged by sound and fullscreen.

**Recorded in:** `docs/SPEC.md` §4.2, tasks 5.1–5.7.

## Read next

- [The extension talks through a helper](native-messaging.md)
- [Passive](../guide/features/passive.md)
