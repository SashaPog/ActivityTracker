# Why it is built this way

```admonish abstract title="In short"
- One page per important decision: what the question was, what else was possible, what was chosen and what it costs.
- They help before you change something: maybe your idea was already considered.
- Such a page is called an *ADR*, Architecture Decision Record.
```

## The base

| | Decision | In one sentence |
| --- | --- | --- |
| 1 | [Rust and Tauri](rust-tauri.md) | The program is written in Rust, its windows in TypeScript and React, held together by Tauri 2. |
| 2 | [One SQLite file](sqlite.md) | All data is in one file on this PC. |
| 3 | [One process, windows are closed for real](one-process.md) | Tracking and windows are one program. |

## What is recorded

| | Decision | In one sentence |
| --- | --- | --- |
| 4 | [Segments instead of samples](segments.md) | The app looks once a second, but it stores stretches of time. |
| 5 | [AFK changes the past](retroactive-afk.md) | If you don't touch anything for 3 minutes, those 3 minutes become AFK, too. |
| 6 | [Only real input counts](raw-input.md) | Input is read from the devices themselves, not from Windows' simple clock. |
| 7 | [Watching counts, but not everywhere](passive.md) | Sound, fullscreen, a call or a video mean: somebody may be there without input. |

## Browser and privacy

| | Decision | In one sentence |
| --- | --- | --- |
| 8 | [The extension talks through a helper](native-messaging.md) | The browser starts a tiny program, and that talks to the app. |
| 9 | [Titles only from confirmed tabs](confirmed-tabs.md) | The title of a browser window is only stored if the extension says which tab that is. |
| 10 | [One gate before the database](privacy-gate.md) | Every name passes one function before it can be stored. |
| 11 | [No network, at all](no-network.md) | The app sends nothing and loads nothing. |
| 12 | [Only Chromium browsers for now](chromium-only.md) | Chrome, Edge, Brave and their relatives work. Firefox doesn't. |

## Around it

| | Decision | In one sentence |
| --- | --- | --- |
| 13 | [The overlay is made of small, ordinary windows](overlay.md) | The overlay never enters a game. It lies above it. |
| 14 | [Two flavours: prod and dev](flavours.md) | The app you use daily and the one you develop are separate in everything. |
| 15 | [Only steps forward, with a backup](migrations.md) | Tables change in numbered steps that run once. |

## How the code is built

| | Decision | In one sentence |
| --- | --- | --- |
| 16 | [Eight crates, enforced by the compiler](crates.md) | The logic is split into eight crates. Who may use whom is fixed. |
| 17 | [The collector in ten parts, proven by recorded days](collector.md) | The most important piece of code was taken apart. |
| 18 | [One description per setting](settings-table.md) | Name, type, default, limits: each setting is described once. |
| 19 | [One definition of counted time](counted-time.md) | What counts as used time is written in one place. |
| 20 | [Types are generated, rights are per window](types.md) | TypeScript gets its types from the Rust code. |
| 21 | [The list that only gets shorter](ratchet.md) | There are strict limits for code. Old code that breaks them is on a list. |

## Not built yet

| | Decision | In one sentence |
| --- | --- | --- |
| 22 | [Modules that can be switched off](modules.md) | Browser, sound, overlay and others can be switched off while the app runs. |
| 23 | [A category per activity](activities.md) | A category is decided once for each distinct thing you did, not for every stored row. |

## How to read them

- The chosen option is **bold**.
- "The price" is meant seriously. Every choice has one.
- If a decision is changed, its page isn't rewritten. It gets the status "replaced by …", and a new page follows. So the reasons of that time can still be read.

```admonish warning title="Watch out"
These pages were written in December 2026 from the spec, the tasks and the measurements. Only for the [overlay](overlay.md) and the [crates](crates.md) was a comparison of options recorded at the time. All others carry a box that says so.
```

## Read next

- [Rust and Tauri](rust-tauri.md): the first one
- [Eight crates](crates.md): the one with the most thorough comparison
