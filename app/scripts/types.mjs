// @ts-check
// `pnpm types:update`: writes app/src/api/generated.ts from the Rust types
// (app/src-tauri/src/ts_types.rs), and app/src/dashboard/live.totals.json
// (commands/same_totals.rs). `cargo test` fails while one is out of date.
import { output } from "./quality/repo.mjs";

output(
  "cargo",
  [
    "test",
    "--quiet",
    "-p",
    "activity-tracker",
    "--lib",
    "--",
    "ts_types",
    "same_totals",
  ],
  { env: { ...process.env, UPDATE_TYPES: "1" } },
);
console.log("generated.ts and live.totals.json are up to date");
