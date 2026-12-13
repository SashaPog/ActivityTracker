# Privacy

What is hidden, how, and the PIN. Part of the [specification](../SPEC.md).

## 6. Privacy

Built so far: incognito windows, browser titles only from confirmed tabs (both §6.6), and the pause (§4.5). The rules, aliases, hashing, the PIN and the screen are planned.

### 6.1 Principle

Whatever is built applies here: rules are evaluated **in the collector before storage**. Data that a rule hides never reaches SQLite, the log, or the UI. Making things more private never needs the PIN; revealing or loosening does.

### 6.2 Rule matching (planned)

| `match_type` | Pattern | Matches |
| --- | --- | --- |
| `url` | exact normalized URL | a single tab |
| `domain` | `reddit.com` (exact host) or `*.reddit.com` (host and all subdomains) | browser segments with that host |
| `title` | keyword, case-insensitive substring | window title or tab title, any app |
| `app` | exe name | the whole app |

Precedence is most specific first (`url` > `domain` (longest) > `title` > `app`). At equal specificity `ignore` beats `alias`.

### 6.3 What is stored per level (planned)

| Level | Normal | Alias | Ignore |
| --- | --- | --- | --- |
| `app_id` | yes | browser/app kept for `domain`/`url`/`title` rules; **NULL** for `app` rules | NULL |
| `title_id`, `url_id`, `site_id` | yes | NULL | NULL |
| `alias_id` | NULL | yes | NULL |
| `addr_hash` | NULL | `sha256(salt ‖ matched_address)`: host for domain rules, URL for url rules, exe for app rules, NULL for title rules | NULL |
| `category_id` | rules | alias's category | NULL |
| segment exists | yes | yes | only if `record_duration = 1` (`private = 1`); otherwise nothing |

- The state (active/afk/...) is always computed normally, so alias time is honest in the totals.
- Aliases apply everywhere because the real data is simply not there: dashboard, reports, tray tooltip, (later) export and notifications.
- Live state in memory (tray tooltip "now: …") uses the same filtered sample, never the raw heartbeat.
- A page genre (§7.6) is stored only on a stored URL, so only at Normal level. Alias and ignore segments have no `url_id`, and the filter drops the genre with the URL.

### 6.4 Hashing, salt and rule storage (planned)

- The salt is 32 random bytes created on first run and stored **outside the DB** in `salt.bin`, encrypted with DPAPI (`CryptProtectData`, current-user scope).
- The hash lets the app group an alias's time by real address and answer "was X ever tracked under an alias?" by re-hashing a typed address. A copied DB alone cannot be dictionary-attacked.
- `privacy_rules.pattern_enc` is DPAPI-encrypted, so the alias → real-address mapping is not readable from a copied DB file.
- **Threat model (shown in the UI help):** protects against someone browsing the dashboard and someone holding a copy of the DB. It does **not** protect against malware or an admin running as the same Windows user.

### 6.5 PIN (planned)

- 4–8 digits, hashed with Argon2id (`argon2` crate, m = 19 MiB, t = 2, p = 1), stored in `settings.pin.hash`.
- **Protected actions:** viewing, editing or deleting privacy rules and aliases' targets; switching to Detailed mode (if `pin.detailed_requires_pin`); changing or removing the PIN; turning off private mode early; (post-MVP) export.
- **Not protected:** adding an ignore or alias rule (quick-add from the extension or tray), pausing, enabling private mode.
- **Unlock session:** valid until the dashboard window closes or 5 min without UI interaction. Held in Rust memory only; commands that need it check `UnlockState`.
- **Throttling:** after 5 failures, lockout of 60 s, doubling per further failure (max 1 h), persisted in settings.
- **No PIN set:** protected actions are open, and the UI suggests setting one.

### 6.6 Other privacy controls

- **Incognito / InPrivate**: the extension is `"incognito": "spanning"`, so the user can turn on "Allow in Incognito" in `chrome://extensions`. Then a focused incognito window is reported as `incognito` (never its URL, title or tab ids; incognito tabs are also left out of `audible` and the popup's URL) and the segment is stored as `app = browser`, no title, no URL, `private = 1`, labelled "Private browsing". Private time comes **only** from that report. Any browser window no fresh report explains (§7.4 rule 4) is "No site data" **without its window title** (it may be an incognito page's). Settings → Tracking shows "Allow in Incognito on/off" per browser.
- **No extension, or not connected**: a browser's window title is **never stored**, with or without privacy rules; only titles of confirmed tabs are (§7.4). The UI warns "Extension not connected: browser titles not recorded" (planned). Applies to the Chromium browsers of §7.4; to the app, Firefox is an ordinary app with window titles, private windows included (open question of the privacy design session).
- **Pause:** §4.5.
- **Blacklist** (planned): `blacklist.apps`; behaves like an `ignore` app rule.
- **Private mode** (planned; "everything now = Private time"): all main samples become `private = 1` with no app/title/url until turned off; state is still computed.
- **Quick add** (planned):
  - The extension's "Hide this site" offers *Ignore* or *Alias…*. It creates a `domain` rule for the current host; the alias name is chosen in the popup from existing aliases or typed new, with the neutral-name hint.
  - The tray's "Hide current app" creates an `ignore` app rule for the focused app (the one before the tray click).
  - Quick add applies from the next sample. Earlier data is not rewritten automatically; the rule dialog offers "Also remove past data for this rule", which deletes matching normal segments and needs the PIN.
- **Neutral-alias hint** (planned): the alias name field shows placeholder examples ("Project B", "Reading") and a warning if the name contains words like secret, private, hidden or porn.

### 6.7 Privacy switched off (planned)

Off removes the rules page, the "Hide…" entries and the making of new rules. **Existing rules keep working,** for new time too, and hidden names stay hidden. A rule stops only when it is deleted, which needs the PIN (§6.5) and the rules page, so privacy has to be on. There is no switch to pause a rule.

### 9.6 Privacy screen (planned)

Needs the PIN when one is set.

- Rules table (type, pattern, level, alias, record duration), add/edit/delete.
- Aliases list (name, category).
- Blacklist.
- PIN set/change/remove, "Detailed mode requires PIN" toggle.
- Threat-model help text.
- The add-rule form works **without** unlocking (more private is always allowed); the existing list is hidden until unlocked.
