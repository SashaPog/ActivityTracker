# Ideas for later

Improvements the owner wants to think about some day. **Not tasks and not planned for implementation:** nothing here is built or scheduled. An idea becomes work only when the owner moves it into `docs/TASKS.md`.

## Privacy

### Encrypted privacy rules (from 6.0, Dec 18)

Decided for now: rule patterns are stored **unencrypted** (6.0). A copied database file shows which address stands behind an alias; only the PIN guards the rules in the app. Options for later:

- **DPAPI only.** The patterns and the salt are encrypted with a key of the Windows account. Nothing to type. Lost after reinstalling Windows or moving the database to another PC.
- **DPAPI plus a copy of the key under the PIN.** One privacy key encrypts patterns and salt; it is stored twice, under DPAPI for daily use and under the PIN for moving to another PC (enter the PIN once there). A short PIN can be guessed from a copied database in hours or days.
- **DPAPI plus a recovery code.** As above, but a long code shown once replaces the PIN. Cannot be guessed; can be lost.

Whichever is chosen, rules must work from Windows start without typing anything, so a key that exists only under the PIN is not enough. And it needs an answer for rules that cannot be decrypted: the proposal was that all main time becomes "Private time" with a banner until the rules are restored or deleted.

### Configurable precedence of rule types (from 6.0, Dec 18)

Decided for now: the order is fixed, `url` > `domain` > `title` > `app` (6.0), and the rule form's test box shows which rule wins. Idea: let the user change the order, for example so that a `title` → Ignore rule beats a `domain` → Alias rule. Against it: one more setting few people would understand, and a changed order can loosen privacy, so it would need the PIN.

### Reset the PIN with an authenticator app (from 6.0, Dec 18)

Decided for now: a forgotten PIN is reset together with all privacy rules (6.0). Idea: keep the rules by confirming the reset with a code from Google or Microsoft Authenticator (TOTP). TOTP needs no network: the app and the phone share a secret once (a QR code when the PIN is set), and each computes the same 6-digit code from that secret and the clock. Open: the secret lies on the disk, so while rules are unencrypted, anyone with a copy of the database could compute the codes too; it fits best together with encrypted rules (above).

## Dashboard

### Explain foreground and background time (owner, Dec 19)

Seen in testing: active in ChatGPT while music plays in a YouTube tab. The music counts as Listening on the background layer, and passive time does not grow. That is as specified: passive is something playing **in front** without input, and background time is not added to used time, so one minute is never counted twice. Idea: say this in the interface (a hint at the Listening row or the summary), so it does not look like lost time. For the page design (DS.1).

### The day as a list in order (owner, Dec 19)

What did I do yesterday at 15:30? A list from morning to night: "15:30–15:40 video X", "15:50–16:20 AFK", and so on. The timeline (7.3) shows the same as a strip with tooltips; if that is enough, this is not needed. **Decided (Dec 22):** part of the approved design, as a view of the timeline (7.3, §9.3).

## Categories

### Manual category fixes (from 7.0, Dec 19)

Decided for now: no category is set on single segments by hand; categories come only from rules and aliases, and the timeline makes rules (7.0, §5.3.4). Idea: select a stretch on the timeline and give it another category, which beats the rules and keeps the past as it was. Worked out in the session (Dec 18) before it was dropped: a fix covers whole segments (the selection snaps to their edges, segments are never split, only the collector writes them) and takes its new category's default productivity; deleting a category moves its fixes with its time, or removes them. The unused columns `segments.category_id` and `category_manual` are still there for it.

## Modules

### A module that is off also leaves the screens (from R.15.6, Dec 22)

Decided for now: a module that is off stops tracking (R.15.x), but the screens still show its parts: the Background layers rows and charts, the passive reasons of a source that is off, the browser pages. Idea: switching a module off also hides what belongs to it in the dashboard, the timeline, the statistics and the settings, so that nobody sees an empty menu for a feature they turned off. Old data of that module stays stored. It needs a list of which screen part belongs to which module, and a rule for old rows (shown, or hidden with a note). To think about with the UI design.

## Sharing

### A website of its own (owner, Dec 31)

After the MVP: a site, for example on GitHub Pages, with a front page that shows what the app is, the installer to download, the user guide and documentation. To be thought through before it is planned: what the pages say, whether the guide for developers belongs there too, and GitHub releases as the place of the installer. The texts of `README.md`, `README.uk.md` and `PRIVACY.md` are a start.
