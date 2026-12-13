# The parts

```admonish abstract title="In short"
- One Windows program does nearly everything: it observes, decides, stores and shows.
- A browser extension reports the open tab, through a tiny helper program.
- All data is in one SQLite file. Nothing goes to the internet.
```

## The whole system

```mermaid
flowchart LR
  subgraph PC["Windows"]
    WIN["Window in front,<br/>input, sound, lock, sleep"]
  end
  subgraph Browser
    EXT["Extension"]
  end
  subgraph App["activity-tracker.exe"]
    SRC["Sources<br/>look once a second"]
    COL["Collector<br/>decides and merges"]
    STAT["Statistics"]
    UI["Dashboard, tray,<br/>overlay"]
  end
  HOST["native-host.exe"]
  DB[("tracker.db")]
  WIN --> SRC --> COL --> DB --> STAT --> UI
  EXT --> HOST --> COL
  COL -. "what is not stored yet" .-> STAT
```

Read it from left to right:

1. The **sources** ask Windows what is going on.
2. The **collector** turns that into segments. It is the heart of the app, and all hard decisions are made there.
3. The **database** keeps the segments.
4. The **statistics** add them up: today, this week, per app, per site.
5. The **user interface** shows the result. It calculates very little itself.

## Two programs

| Program | Runs | Job |
| --- | --- | --- |
| `activity-tracker.exe` | From log-in to log-off, in the tray | Everything above |
| `native-host.exe` | Started by the browser, ends with it | Passes messages between the extension and the app |

```admonish question title="Why a second program?"
A browser extension can't open a connection to a program that already runs. It can only start a program of its own and talk to that. So this one is as small as possible: it passes messages on and knows neither the database nor the rules.
```

## Two languages

- **Rust** does everything that runs all the time. It is fast, uses little memory, and can call Windows directly.
- **TypeScript** with React draws the windows. They are web pages inside a WebView (the engine of Edge, part of Windows).

[Tauri](https://tauri.app) connects the two: it opens the windows, and lets the page call Rust functions, which are called *commands*.

When you close the dashboard, its page is thrown away and only the Rust part goes on. That saves memory, because a web page is by far the largest part.

## Read next

- [One second, step by step](one-second.md)
