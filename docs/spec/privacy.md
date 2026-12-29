# Privacy

What is hidden, how, and the PIN. Part of the [specification](../SPEC.md).

## 6. Privacy

Built in phase 6 (the decisions of the privacy design session, task 6.0, Dec 18); what is still planned says so.

### 6.1 Principle

Rules are evaluated **in the collector before storage**, for every layer (main and background).

- **Alias** and **Ignore:** what the rule hides never reaches the log or the UI, not even with the PIN. It does not reach SQLite either, unless an Alias rule was told to keep the real names (§6.3).
- **Hidden:** the data is stored, but no screen shows the real names without the PIN, only the dashboard shows them with it, and the log never does.

Making things more private never needs the PIN; revealing or loosening does. Privacy is part of the core and cannot be switched off (§6.7).

### 6.2 Rule matching

| `match_type` | Pattern | Matches |
| --- | --- | --- |
| `url` | exact normalized URL | a single tab |
| `domain` | `reddit.com` (exact host) or `*.reddit.com` (host and all subdomains) | browser segments with that host |
| `title` | keyword, case-insensitive substring | window title or tab title, any app |
| `app` | exe name | the whole app |

Precedence is most specific first: `url` > `domain` (longest) > `title` > `app`. At equal specificity the more private level wins: `ignore` > `alias` > `hidden`, then the older rule. Title matching ignores case, also beyond ASCII.

The order is fixed; there is no setting for it. A configurable order is an idea for later (`docs/IDEAS.md`).

### 6.3 What is stored per level

| Level | Normal | Hidden | Alias | Ignore |
| --- | --- | --- | --- | --- |
| `app_id` | yes | yes | browser/app kept for `domain`/`url`/`title` rules; **NULL** for `app` rules | NULL |
| `title_id`, `url_id`, `site_id` | yes | yes | NULL | NULL |
| `alias_id` | NULL | NULL | yes | NULL |
| `addr_hash` | NULL | NULL | `sha256(salt ‖ matched_address)`: host for domain rules, URL for url rules, exe for app rules, NULL for title rules | NULL |
| category | rules, per activity (§5.3) | rules, per activity | alias's category | none |
| segment exists | yes | yes | yes | only if `record_duration = 1` (`private = 1`); otherwise nothing |
| shown without the PIN | names | the rule's alias name if it has one, else "Private time" | alias name | "Private time" |

- The state (active/afk/...) is always computed normally, so alias, Hidden and private time are honest in the totals.
- Aliases apply everywhere because the real data is simply not there: dashboard, reports, tray tooltip, (later) export and notifications.
- Live state in memory (tray tooltip "now: …") uses the same filtered sample, never the raw heartbeat.
- A page genre (§7.6) is stored only on a stored URL, so at Normal and Hidden level. Alias and ignore segments have no `url_id`, and the filter drops the genre with the URL.

**Hidden** is not written into segments. It is resolved per distinct activity (app, site, URL, title; §5.3.1) and kept in a small table (`hidden_activities`: activity → rule, §5), recomputed when a Hidden rule is added, changed or deleted. An activity is hidden if **any** Hidden rule matches it, also one that a more private rule outranks (that one does not convert the past by itself). So a new Hidden rule also hides past data, and deleting one (with the PIN) shows it again. The one definition of counted time replaces the names of a Hidden activity by its cover name (alias or "Private time") unless the dashboard is unlocked; overlay, tray, popup and reports always get the cover name. The activity key (`activities`) is shared with categories, which keep their results in a table of their own (decided in 7.0).

**Past data.** A new Alias or Ignore rule offers "Also apply to past data" (on by default; no PIN, since it only makes data more private). Matching past segments are **converted, not deleted**: their names are cleared as in the table above, an Alias gets its `alias_id` and `addr_hash`, an Ignore becomes `private = 1` (even without `record_duration`), so the totals of past days stay the same. A Hidden rule needs no conversion.

**Keeping the real names** (owner, Dec 30). A new Alias rule chooses "Keep the real name in the database" (on by default; `privacy_rules.keep_name`). The choice is made once; editing the rule does not change it.

- Segments are stored as the table says. The real app, title, site and page go to `kept_names` (the segment points to its row, `segments.kept_id`), a table that no screen, report or search reads. So they are not shown while the rule stands, also not with the PIN. A copy of the database file holds them in clear (§6.4). A page genre is not kept.
- "Also apply to past data" keeps the names of the converted past too.
- Deleting the rule (with the PIN) gives the names back, and its time is as if the rule had not been there. Names that another keeping Alias rule covers wait for that rule; names that another Ignore rule or a not keeping Alias rule covers are dropped.
- "Apply to past data" of an Ignore rule, or of an Alias rule that does not keep, drops the kept names it covers. "Reset PIN" drops all kept names.
- Without the choice the real names are never stored, the form says that deleting the rule cannot bring them back, and the deletion says it again. From then on the app is recorded as usual.

**Giving time back** (owner, Dec 26; only for rules made before the choice above, `keep_name` NULL): deleting an Alias rule of type `domain` or `url` offers to give its past time back to the site (off by default). The segments whose alias and hash are the rule's get the site again (a site rule: its own domain, whatever the subdomain was) and, for a `url` rule, the page. Titles, and the pages of a site rule, stay gone. An address that another Alias or Ignore rule names stays. For this the hash of a `domain` rule is of the rule's domain, not of the host.

### 6.4 Hashing, salt and rule storage

- The salt is 32 random bytes created on first run and stored **outside the DB** in `salt.bin` in the data folder. It is not encrypted.
- The hash lets the app group an alias's time by real address and answer "was X ever tracked under an alias?" by re-hashing a typed address.
- Rule patterns are stored **as plain text** in `privacy_rules.pattern` (decided in 6.0). While a rule exists, a copy of the DB shows which address stands behind its alias. Once it is deleted, its alias segments keep only the hash, which a copied DB without `salt.bin` cannot be dictionary-attacked for.
- If `salt.bin` is lost (another PC, a new install), a new salt is made. Old hashes still group among themselves, but a typed address no longer finds them.
- Encrypted rules (DPAPI, a key under the PIN, a recovery code) are ideas for later (`docs/IDEAS.md`).
- **Threat model (shown in the UI help):** protects against someone browsing the dashboard on this PC (with a PIN set). It does **not** protect against someone holding a copy of the DB file (rules and Hidden data are readable there), malware, or an admin running as the same Windows user.

### 6.5 PIN

- Optional. 4–8 digits, hashed with Argon2id (`argon2` crate, m = 19 MiB, t = 2, p = 1), stored in `settings.pin.hash`.
- **Protected actions:** viewing, editing or deleting privacy rules and aliases' targets; seeing the real names of Hidden time; switching to Detailed mode (if `pin.detailed_requires_pin`); changing or removing the PIN; turning off private mode early; (post-MVP) export.
- **Not protected:** adding a rule of any level (quick-add from the extension or tray too), applying a new Alias or Ignore rule to past data, pausing, enabling private mode.
- **Unlock session:** valid until the dashboard window closes or 5 min without UI interaction. Held in Rust memory only; commands that need it check it and answer `pin_required`. While locked, the app list leaves out the apps of `app` rules.
- **Throttling:** after 5 failures, lockout of 60 s, doubling per further failure (max 1 h), persisted in settings.
- **No PIN set:** protected actions are open, and the UI suggests setting one.
- **Forgotten PIN:** "Reset PIN" in the PIN dialog, after a confirmation that says what is lost. It removes the PIN and **all privacy rules**. Hidden time loses its real names and keeps its time, as its alias or "Private time" (converted as in §6.3). Alias segments stay as they are, and the aliases list stays. From then on everything is recorded as usual, since no rules are left. There is no email or other online recovery (§0: no network); resetting through an authenticator app is an idea for later (`docs/IDEAS.md`).

### 6.6 Other privacy controls

- **Incognito / InPrivate**: the extension is `"incognito": "spanning"`, so the user can turn on "Allow in Incognito" in `chrome://extensions`. Then a focused incognito window is reported as `incognito` (never its URL, title or tab ids; incognito tabs are also left out of `audible` and the popup's URL). Any browser window no fresh report explains (§7.4 rule 4) is "No site data" **without its window title** (it may be an incognito page's). Settings → Tracking shows "Allow in Incognito on/off" per browser.
  - The setting `privacy.incognito` chooses what an incognito report records: `time_only` (the default, as today: `app = browser`, no title, no URL, `private = 1`, shown as "Private time") or `not_tracked` (no segment; the time is a gap). There is no choice to track incognito windows in full. Private time comes **only** from that report.
- **No extension, or not connected**: a browser's window title is **never stored**, with or without privacy rules; only titles of confirmed tabs are (§7.4). The UI warns "Extension not connected: browser titles not recorded" (planned). Applies to the Chromium browsers of §7.4.
- **Firefox**: until it is supported (task 8.11), no window title of Firefox or its forks (LibreWolf, Waterfox, Zen) is stored, private windows included; the app records "Firefox" only.
- **Pause:** §4.5.
- **Never-recorded apps:** not a list of its own. The privacy screen shows the `app` → Ignore rules apart, as "Apps never recorded".
- **Private mode** ("everything now = Private time"): all samples, main and background layers, become `private = 1` with no app/title/url until turned off; state is still computed.
- **Quick add:**
  - The extension's "Hide or change this site…" (web pages only, not incognito) opens the dashboard on the Privacy screen with the rule window (owner, Dec 26; the popup has no form of its own, so the PIN is only ever typed in the app). For a site no rule covers it is "Add rule" with `*.` and the registrable domain filled in (`*.reddit.com` on `old.reddit.com`; an IP address or a name without a dot stays as it is). For a site under a rule it is that rule's edit window, with "Delete rule…" (and giving time back, §6.3); a locked session asks for the PIN first.
  - The tray's "Hide current app…" creates an `ignore` app rule (no time kept) for the app the user was in last. Windows is asked for it (the window nearest the front that is no shell, floating or own window), so private mode and other rules change nothing.
  - Both let the user choose whether past data is converted too (§6.3), and say that this cannot be undone: the checkbox of the rule window, Yes / No / Cancel in the tray's box.
  - Private mode is switched in the tray or on the Privacy screen; turning it off needs the PIN. The popup says that it is on.
- **Neutral-alias hint:** the alias name field shows placeholder examples ("Project B", "Reading") and a warning if the name contains words like secret, private, hidden or porn.

### 6.7 Always on

Privacy is part of the core, not a module: there is no switch (decided in 6.0). The rules page, the "Hide…" entries and private mode are always there, and a rule stops only when it is deleted, with the PIN (§6.5). There is no switch to pause a rule.

### 9.6 Privacy screen

Needs the PIN when one is set.

- Rules table (type, pattern, level, alias, what of the time is kept), add/edit/delete.
- The rules can be searched by pattern or name and filtered by match and level, on the card and in its window.
- The add-rule form has the same search in the recorded history as the category rules (§9.5): a pick fills in type and pattern (app, `domain`, or `url` for one page), and the form shows what it covers now. Without the PIN it finds no Hidden names.
- "Also apply to past data" for a new Alias or Ignore rule, and "Keep the real name in the database" for a new Alias rule (§6.3).
- Aliases list (name, category).
- Apps never recorded (the `app` → Ignore rules).
- Incognito: time only / not tracked (§6.6).
- PIN set/change/remove/reset, "Detailed mode requires PIN" toggle.
- Threat-model help text.
- The add-rule form works **without** unlocking (more private is always allowed); the existing list is hidden until unlocked.
