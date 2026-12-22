---
paths:
  - "browser-extension/**"
---

# browser-extension

A Chromium MV3 extension in plain JS (`// @ts-check`), without a build step. It talks to the app through `native-host` and a named pipe. Protocol: `docs/spec/browser.md` §7.

- **The whole folder ships** with the installer. Nothing for developers may be in it: no docs, tests or notes. `release:check` fails on a `.md` file.
- Logic goes in pure modules without `chrome.*`: `protocol.js` (messages to the app), `report.js` (tab, focus, sound), `videoPages.js` (which pages play), `popupModel.js` (what the popup shows). `background.js` (events), `connection.js` (the port), `reports.js` (what is sent), `session.js` (the state), `popup.js` and `video.js` only connect them to the browser. Tests: `app/src/extension.test.ts`.
- **Privacy:** for an incognito window only "incognito" is reported, never its URL, title or tab ids. `video.js` runs in every page: it reports only whether a video plays.
- No network calls and no new permission without the owner's decision: the browser shows each to the user.
- `tokens.css` is a copy of the app's tokens, kept equal by a test. Edit the app's file, then copy it.
- The service worker can stop at any moment: keep no state only in memory that can't be rebuilt.
- After an edit run `pnpm ext:dev` and reload the dev extension in `chrome://extensions`.
