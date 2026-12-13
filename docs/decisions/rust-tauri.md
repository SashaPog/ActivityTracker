# 1. Rust and Tauri

```admonish abstract title="In short"
- The program is written in Rust, its windows in TypeScript and React, held together by Tauri 2.
- Reason: it runs all day next to games, so it must need next to nothing.
- **Status:** Built. **Since:** the first version.
```

## Context

The app has to ask Windows something every second, all day, also while a game needs every bit of the PC. At the same time it needs a good-looking dashboard, and the owner should be able to read and change the user interface.

## Options

| Option | For | Against |
| --- | --- | --- |
| **Rust + Tauri** | Small and fast. The windows use the browser engine that Windows already has | Rust is hard to learn |
| C# with WPF | At home on Windows | Brings a runtime and a garbage collector. The interface is not TypeScript |
| Electron | Everything in one language | Ships and runs a whole browser, even for a tray icon |
| Java | The owner knows it | A virtual machine in memory all day, and Windows calls are awkward |

```admonish info title="Options added later"
The records name the choice and its reason, but no full list of alternatives. This comparison was made when the page was written.
```

## Decision

Rust for everything that tracks, stores and calculates. TypeScript and React for everything you see. The original idea says why: low use of resources next to games, and a strict compiler that finds mistakes before the app runs.

## Consequences

**Good**

- In the tray it needs about 4 MB and almost no processor time.
- The compiler catches whole groups of mistakes, such as two threads writing the same data.

**The price**

- Two languages. Types have to be [kept in step](types.md).
- Rust has to be learned. This guide is partly an answer to that.

**Recorded in:** `docs/SPEC.md` §1, `docs/PERF.md`.

## Read next

- [One process, windows are closed for real](one-process.md)
- [Reading Rust](../guide/start/rust-values.md)
