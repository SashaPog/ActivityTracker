// @ts-check
// `pnpm types:update`: writes app/src/api/generated.ts from the Rust types
// (app/src-tauri/src/ts_types.rs). `cargo test` fails while it is out of date.
import { output } from "./quality/repo.mjs";

output(
  "cargo",
  ["test", "--quiet", "-p", "activity-tracker", "--lib", "ts_types"],
  { env: { ...process.env, UPDATE_TYPES: "1" } },
);
console.log("app/src/api/generated.ts is up to date");
