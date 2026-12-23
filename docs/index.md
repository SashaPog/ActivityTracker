# Welcome

```admonish abstract title="In short"
- This guide explains how Activity Tracker works, from the big picture down to single features.
- You don't need to know Rust or the project. Each new word is explained where it first matters.
- Pages are short. Follow "Read next" at the bottom, or jump with the sidebar and the search.
- It describes the code **as it is now** (version 0.5.1 plus what 0.5.2 will add, such as the module switches). Only the pages under *Planned* describe what doesn't exist yet.
```

## Who this is for

For someone who can read a little code in any language and wants to understand, check or change this app.

## Where to start

| You want to… | Read |
| --- | --- |
| understand the idea, in 10 minutes | [What the app does](guide/start/what-it-does.md), then [Five ideas](guide/start/five-ideas.md) |
| understand how it works | the above, then all of *Big picture*, starting with [The parts](guide/big-picture/parts.md) |
| look up one feature | its page under *Features*, for example [AFK](guide/features/afk.md) |
| know one part of the code | its page under *Modules*, for example [the collector](guide/modules/collector.md) |
| know why it is like this | [Decisions](decisions/overview.md): one page per important choice, with its price |
| judge what comes next | [What is planned](guide/planned/overview.md): per feature what is decided and what is still open |
| change something | [Run it on your PC](guide/start/run-it.md), the two pages on [reading Rust](guide/start/rust-values.md), then a recipe under *How-to*. The easiest is [an app on a list](guide/how-to/add-to-list.md) |

## How the pages are made

- **In short**, the box at the top, is the whole page in a few lines. If you know it all, skip the page.
- **Why** boxes give the reason for a choice.
- **Watch out** boxes name a mistake that is easy to make.
- **If you know Java** boxes compare with Java. Skip them if you don't: nothing depends on them.
- **Planned** boxes name something that will change soon. They are short. The detail is under [What is planned](guide/planned/overview.md).
- Folded blocks hold details you can skip. Click to open:

<details>
<summary>An example of a folded block</summary>

Nothing on a page depends on what is in here.

</details>

Code under the name of a file is copied from that file. Lines that were left out are marked with `…`. Code in recipes isn't in the app: it shows what you would add.

## Other documents

The guide explains. These files in `docs/` decide:

| File | Holds |
| --- | --- |
| `SPEC.md` and `spec/` | What the app must do, in full detail. If guide and spec differ, the spec is right |
| `ARCHITECTURE.md` | How the code is built, in short form for people who know it |
| `TASKS.md` | What is done and what comes next |
| `QUALITY.md` | The rules for code and the checks |

The [Rust API docs](api/tracker_engine/index.html) list every type and function. They are generated from the comments in the code.

## Read next

- [What the app does](guide/start/what-it-does.md)
