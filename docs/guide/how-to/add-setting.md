# Add a setting

```admonish abstract title="In short"
- A setting is one entry in a list. Reading, checking and storing come for free.
- Example: "Show desktop time", a checkbox for the dashboard.
- Six steps. The first two are Rust, then the types are generated, then one small component and one row.
```

The example is made up, but the steps were carried out exactly like this, with all checks green.

## 1. Describe it

In `crates/tracker-store/src/settings.rs`, beside the others:

```rust
/// The summary shows desktop time beside used time.
pub static DASHBOARD_SHOW_DESKTOP: Setting<bool> = Setting {
    key: "dashboard.show_desktop",
    module: CORE,
    writer: Writer::Ui,
    default: || true,
    check: any,
};
```

- `Setting<bool>`: yes or no.
- `key`: the name in the table. It stays forever, so choose it with care.
- `writer: Writer::Ui`: the user may change it.
- `default: || true`: what counts without a row. So nothing changes for existing users.
- `check: any`: each value of the type is fine. A number would have `within(…)` here.

Then add it to the list `SETTINGS` in the same file:

```rust
    &DASHBOARD_SHOW_DESKTOP,
```

Forget this, and nobody finds it: the user interface only gets settings that are on this list.

## 2. Tell the test

A test goes through **all** settings: is the default right, are good values taken and bad ones refused? In `core_cases()` in `app/src-tauri/src/settings.rs`:

```rust
            case("dashboard.show_desktop", json!(true), BOOL, NO_BOOL),
```

Name, default, good values, bad values. Without this line the test fails and tells you so.

## 3. Generate the types

```text
pnpm types:update
```

Now `app/src/api/generated.ts` knows the key. If you mistype it in TypeScript, it doesn't compile.

## 4. Use it

A new file `app/src/dashboard/DesktopTime.tsx`. It asks for the setting and draws the line, or nothing:

```tsx
export function DesktopTime({ ms, seconds }: { ms: number; seconds: boolean }) {
  const [shown, setShown] = useState(true);
  useEffect(() => {
    void settingsGet().then(
      (s) => {
        setShown(s["dashboard.show_desktop"]);
      },
      () => undefined,
    );
  }, []);
  if (!shown) return null;
  return (
    <div className="label">
      Desktop {formatDuration(ms, { seconds })}, not counted
    </div>
  );
}
```

- `useState(true)`: until the answer is there, show it.
- `useEffect(…, [])`: do this once, when the component appears.
- `() => undefined`: if the question fails, it stays as it is.

The real component also keeps the line's `title` text. In `SummaryCard.tsx`, the old lines are replaced with `<DesktopTime ms={summary.desktop_ms} seconds={seconds} />`.

## 5. Let the user change it

In `app/src/settings/GeneralPage.tsx`, a row like the one above it:

```tsx
function DesktopRow() {
  const { settings, change } = useSettingsStore();
  const { error, save } = useSave();
  return (
    <>
      {settings !== null && (
        <SwitchRow
          label="Show desktop time"
          checked={settings["dashboard.show_desktop"]}
          onChange={(on) => {
            save(change({ "dashboard.show_desktop": on }));
          }}
        />
      )}
      {error && <p className="error">{error}</p>}
    </>
  );
}
```

and `<DesktopRow />` below `<SecondsRow />`.

- `useSettingsStore` holds the settings for all pages. `change` sends the new value, one change after the other.
- `useSave` shows the error if Rust refuses.
- The tick only moves when Rust has stored the value. So the checkbox never shows something that isn't true.

```admonish question title="Why a component for so little?"
Functions and files have size limits. A row of its own stays readable and stays under them.
```

## 6. Finish

1. Add the key to the table in `docs/spec/store.md`.
2. `pnpm quality:update`, if a file on the list got shorter.
3. `pnpm check:all`.
4. `pnpm tauri dev`: click it, restart, look whether it is remembered.

## If the collector needs it

Then one more step: the value goes into `Config` (`crates/tracker-engine/src/collector/config.rs`), and the part that uses it reads it in `configure`. The new value is sent automatically after each change. See [Settings](../features/settings.md).

```admonish warning title="Watch out"
Never change the meaning of an existing key. Somebody has the old value in the table. Take a new key.
```

## Read next

- [Settings](../features/settings.md): what happens with a change
- [Add a statistics query](add-statistic.md)
