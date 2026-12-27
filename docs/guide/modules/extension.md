# The browser extension

```admonish abstract title="In short"
- Plain JavaScript, no build step. The folder is shipped as it is.
- `background.js` listens to the browser, the pure files (`protocol.js`, `report.js`, `videoPages.js`, `popupModel.js`) think, `video.js` looks for playing videos.
- It sends only to the helper on this PC.
- The browser may stop it at any moment, so it can rebuild everything it knows.
```

## What is in it

| File | Job |
| --- | --- |
| `manifest.json` | Name, version, permissions |
| `background.js` | Listens to tabs and windows |
| `protocol.js`, `report.js`, `videoPages.js`, `popupModel.js` | All decisions, as functions without any browser call |
| `connection.js`, `reports.js`, `session.js` | The port to the app, what is sent, and the state of the worker |
| `video.js` | Runs in each page: does a video play that can be seen? |
| `popup.html`, `popup.js`, `popup.css` | The small window behind the icon |
| `flavour.js` | Prod or dev |

## From a click to a message

```mermaid
flowchart TD
  C["You click a tab"] --> E["browser calls<br/>onActivated"] --> Q["ask: which tab<br/>is in front?"] --> R["report.js builds<br/>the message"] --> S["send"]
```

`browser-extension/reports.js`:

```js
    const msg = session.genres.tagReport(
      focusReport(win, tab ?? null, session.popups > 0, Date.now()),
    );
    const key = reportKey(msg);
    if (!msg || (onlyChanges && key === session.lastReport)) return;
    session.lastReport = key;
    send(msg);
```

- `focusReport` is in `report.js`. It gets window and tab as plain objects and returns the message: a tab, `focus_none` or `incognito`.
- `tagReport` adds the genre of a YouTube video, when genres are on (they are off for now).
- `reportKey` is a short form of it, to compare.
- Every 2 seconds the same is done with `onlyChanges`. Nothing is sent if nothing is new.

```admonish question title="Why ask again every 2 seconds?"
Browsers sometimes forget an event, for example after a window from another program was in front. One missed event would put the rest of the hour on the wrong site.
```

## The video watcher

`video.js` is the only code in your pages. It reads no text and no address. Its one answer is yes or no:

`browser-extension/video.js`:

```js
      chrome.runtime.sendMessage({ t: "video", playing }).catch(() => {
```

A silent video only counts if it is large: 30 % of the page, or about the size of 854 × 480. So small ads don't. More in [Video in the browser](../features/video.md).

## What it may do

| Permission | For |
| --- | --- |
| `tabs` | Address and title of the active tab |
| `nativeMessaging` | Talk to the helper |
| `scripting`, all sites | Put `video.js` into pages |

The browser shows these to each user. A new one is therefore the owner's decision.

```admonish warning title="Watch out"
- The **whole folder** goes to the users. Notes or tests in it would, too. The tests are in `app/src/extension.test.ts`.
- After a change, run `pnpm ext:dev` and press ↻ at the dev extension. Until then the old code runs.
```

## Read next

- [How the extension connects](../features/extension.md)
- [tracker-browser](browser.md): who receives the messages
