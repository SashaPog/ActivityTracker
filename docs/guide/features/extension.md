# How the extension connects

```admonish abstract title="In short"
- The extension can't talk to the app directly. The browser starts a small helper in between.
- All of it stays on the PC: no network, no open port.
- If a link breaks, it is rebuilt, and the extension tells everything again.
```

## The way of a message

```mermaid
flowchart LR
  E["Extension<br/>in the browser"] -- "Native Messaging" --> H["native-host.exe<br/>started by the browser"]
  H -- "named pipe" --> A["App"]
  A -. "status" .-> H
  H -. "status" .-> E
```

1. The extension asks the browser for the program `native-host`.
2. The browser looks in the Windows registry where it is, and starts it.
3. The helper opens a *pipe* to the app. A pipe is a connection between two programs on the same PC.
4. From then on it passes each message on, without reading it.

```admonish question title="Why a helper?"
It is the only way that browsers offer. The alternative would be a small web server in the app. But any web page and any program could try to reach that.
```

## What the extension says

| Message | When |
| --- | --- |
| `hello` | At the start: which browser, which version |
| `tab` | You see another tab, or its title or address changed |
| `focus_none` | No window of this browser is in front |
| `incognito` | An incognito window is in front. Nothing else is said |
| `audible` | Which tabs play something |
| `video` | A video that can be seen started or stopped |
| `keepalive` | Every 20 seconds: "I'm still here" |
| `get_status` | The popup is open and wants numbers, every second |

A tab message looks like this:

```json
{ "t": "tab", "v": 1, "ts": 1797242419300, "window_id": 1, "tab_id": 8,
  "url": "https://github.com/me/app/pulls", "title": "Pull requests", "audible": false }
```

Browsers sometimes forget to report a change of focus. So the extension also checks every 2 seconds and sends what is different.

## When something is missing

| Situation | What happens |
| --- | --- |
| The app isn't running | The helper tries the pipe every 5 seconds. Messages are dropped meanwhile |
| The app starts again | It says `resync`, and the extension tells everything anew |
| The helper can't be started | The extension tries again after 1 s, 2 s, … up to a minute |
| The extension is gone | The app forgets its tabs. Browser time goes on without sites |

```admonish question title="Why are messages dropped and not kept?"
They describe how it is **now**. An hour later, nobody needs to know which tab was in front. After `resync` the app knows the present again.
```

<details>
<summary>How the browser finds the helper</summary>

At each start the app does three things:

1. It copies `native-host.exe` into its data folder, under a name that contains a checksum.
2. It writes the file `native-host.json` there. It says where the copy is, and which extension may use it.
3. It writes the path of that file into the registry, once per browser. Only for your user, so no admin rights are needed.

Why a copy? The browser keeps the helper running. A running program can't be replaced, so an update of the app would fail. The copy of the new version has another name and simply lies beside the old one. The code is in `crates/tracker-browser/src/registration.rs`.

</details>

## The popup

A click on the extension's icon shows the site, its time today and your total. If the app isn't running it says so. The popup calculates nothing: it asks the app each second.

*Hide or change this site…* sends the app one message, and the app opens its window for a [privacy rule](privacy-rules.md) of that site. The PIN is only ever typed there, not in the browser.

```admonish warning title="Watch out"
The extension has to be installed in **each** browser profile, and it needs "Allow in Incognito" to recognize private windows. It comes with the app, not from the web store.
```

## When the module is off

With the [Browser module](modules.md) off, the app has no pipe and takes its entry for the browsers away again. Before it closes, it sends `bye`, and the extension shows "Switched off". On again, the app registers anew and the extension connects by itself.

## Read next

- [Sites](sites.md): what the app does with a `tab`
- [Threads and messages](../big-picture/threads.md)
