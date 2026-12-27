# Kinds and rules of apps

```admonish abstract title="In short"
- Each app has a *kind*: app, browser, game or system.
- The kind decides the AFK limit, which signals count, and the block on the dashboard.
- The kind is found automatically. What you set by hand always wins.
```

## What a kind decides

| Kind | AFK limit | Signals that count | Block |
| --- | --- | --- | --- |
| app | 180 s | all | Apps |
| browser | 300 s | all | Browser |
| game | 60 s | microphone and video | Games |
| system | 180 s | all | Apps |

(No app gets *system* automatically.)

The three limits can be changed in *Settings → Tracking*, from 30 seconds to 30 minutes.

## How a kind is found

When an app is seen for the first time, the first rule that fits wins:

1. Its file name is on the list of browsers → **browser**.
2. It is on the list of known games → **game**.
3. It is a known tool or launcher → **app**.
4. Its folder is a game library, like `\steamapps\common\` → **game**.
5. Otherwise → **app**.

**Examples**

| File | Kind | Rule |
| --- | --- | --- |
| `chrome.exe` | browser | 1 |
| `aion2.exe` | game | 2 |
| `D:\SteamLibrary\steamapps\common\wallpaper_engine\wallpaper64.exe` | app | 3 |
| `D:\SteamLibrary\steamapps\common\Hades\Hades.exe` | game | 4 |
| `code.exe` | app | 5 |

`crates/tracker-base/src/model/app.rs`:

```rust
        if browsers::by_exe(exe_name_lower).is_some() {
            AppKind::Browser
        } else if GAME_EXES.contains(&exe_name_lower) {
            AppKind::Game
        } else if Self::is_known_tool(exe_name_lower, exe_path) {
            AppKind::App
```

`exe_name_lower` is the file name in lower case, so that `Chrome.EXE` is found too. `.is_some()` asks whether the search found anything.

## Rules for a single app

Under *Settings → Passive → Apps and games* each app can have its own kind, limit and signals. They are looked up from special to general:

```text
limit of this app?  →  yes: take it
                    →  no:  limit of its kind
```

**Example.** Browsers have 300 s. You give Firefox 600 s. Firefox now waits 10 minutes, Chrome still 5. If you press *Reset* on Firefox, it follows its kind again, also when you change that later.

```admonish question title="Why store 'not set' instead of a copy?"
If each app held a copy of the limit, a change of the general one would reach no app at all. An empty field means "follow the general rule".
```

```admonish warning title="Watch out"
A rule counts from the next second on. Time that is already stored isn't judged again.
```

## Read next

- [Passive](passive.md): the signals in detail
- [Settings](settings.md): how a change gets to the tracker
