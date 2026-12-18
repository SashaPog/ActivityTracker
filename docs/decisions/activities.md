# 23. A category per activity

```admonish abstract title="In short"
- A category is decided once for each distinct thing you did (an *activity*), not for every stored row.
- So a changed rule sorts the whole past anew in a moment, with a preview and Undo.
- **Status:** Decided in session 7.0 (December 17–19, 2026), not built yet. **Since:** planned for 7.1.
```

## Context

Categories come from rules ("youtube.com → Video"). Rules change: you add one, move one up, delete a category. The question is where the result is kept, and what a change does to old days.

There are hundreds of thousands of segments, but most repeat the same app, site, address and title. Those combinations, the activities, are a few thousand.

## Options

| Option | For | Against |
| --- | --- | --- |
| A category in each segment, at write time | Simple to read | A changed rule must rewrite every segment, in batches, for minutes; a preview is expensive; time recorded while the module was off has none |
| **A category per activity, in a small table** | A changed rule recomputes thousands of rows, not hundreds of thousands; preview and Undo are cheap; time recorded while the module was off is sorted when it comes back on | One more table and a join; old days change with the rules |
| A category per segment, frozen | The past never changes | The same thing means different categories on different days; fixing a rule fixes only the future |

## Decision

An activity is one distinct combination of app, site, URL and title. A table `activities` holds only that key; each segment points to its activity. Each module keeps its result in a table of its own: categories in `activity_categories`, the Hidden level of privacy in `hidden_activities`. History follows the current rules. There are no manual fixes of single segments (an idea for later).

## Consequences

**Good**

- A rule change takes under a second (budget: 50,000 activities, 200 rules) and never blocks the collector.
- The preview "what moves where, in hours" and Undo come almost for free.
- Privacy and categories share the key but not their data; switching categories off does not touch Hidden.

**The price**

- Old reports change when a rule changes. Accepted: categories mean the same on every day.
- A title in the key makes many activities for apps whose title changes (an IDE). Still far fewer than segments.
- Segments get one more column, `activity_id`, filled once for existing data by the migration of 6.1.

**Recorded in:** `docs/SPEC.md` §5.3 (`docs/spec/categories.md`), §5 (`docs/spec/store.md`), task 7.0.

## Read next

- [Categories](../guide/planned/categories.md)
- [One gate before the database](privacy-gate.md)
